//! Decodificação BER limitada de requisições LDAP.

/// Tamanho máximo do quadro completo, incluindo o envelope BER.
pub const MAX_FRAME_LEN: usize = 16 * 1024;
pub(crate) const MAX_ATTRIBUTES: usize = 32;

/// Falhas possíveis durante a decodificação de uma mensagem.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeError {
    /// Faltam bytes para completar o envelope.
    Incomplete,
    /// A mensagem ou um campo excede os limites do perfil.
    LimitExceeded,
    /// O envelope ou os campos não seguem a codificação esperada.
    Malformed,
    /// A operação ou opção está fora do perfil implementado.
    Unsupported,
}

/// Requisição decodificada. Pode conter credenciais e não implementa `Debug`.
pub struct Message<'a> {
    /// Identificador LDAP positivo escolhido pelo cliente.
    pub id: i32,
    /// Operação e campos emprestados do quadro original.
    pub request: Request<'a>,
}

/// Operações aceitas pelo decodificador, sem efeito sobre o diretório.
pub enum Request<'a> {
    /// Bind `LDAPv3` com autenticação simples. A senha deve permanecer confidencial.
    SimpleBind {
        /// DN informado pelo cliente, ainda sem validação de schema.
        name: &'a str,
        /// Credencial opaca. Somente um transporte protegido pode aceitá-la.
        password: &'a [u8],
    },
    /// Encerramento da sessão.
    Unbind,
    /// Consulta com filtro de presença.
    Search(Search<'a>),
}

/// Consulta com limites e seleção de atributos informados pelo cliente.
pub struct Search<'a> {
    /// DN base informado pelo cliente, ainda sem validação de schema.
    pub base: &'a str,
    /// Escopo LDAP (0 = base, 1 = um nível, 2 = subárvore).
    pub scope: u8,
    /// Limite solicitado de entradas. Zero pede o limite do servidor.
    pub size_limit: i32,
    /// Limite solicitado em segundos. Zero pede o limite do servidor.
    pub time_limit: i32,
    /// Solicita somente nomes de atributos.
    pub types_only: bool,
    /// Atributo exigido pelo filtro de presença.
    pub present: &'a str,
    /// Atributos solicitados, na ordem indicada na mensagem.
    pub attributes: AttributeSelection<'a>,
}

/// Seleção validada estruturalmente, com no máximo 32 atributos.
pub struct AttributeSelection<'a> {
    encoded: &'a [u8],
}

impl<'a> AttributeSelection<'a> {
    /// Itera pelos nomes solicitados. A seleção vazia conserva a semântica LDAP.
    pub fn iter(&self) -> impl Iterator<Item = &'a str> + '_ {
        let mut reader = Reader(self.encoded);
        std::iter::from_fn(move || std::str::from_utf8(reader.field(0x04).ok()?).ok())
    }
}

/// Lê o tamanho anunciado do primeiro quadro LDAP em um buffer de sessão.
/// O resultado inclui o cabeçalho e pode ser maior que os bytes já recebidos.
///
/// # Errors
///
/// Retorna erro se o cabeçalho estiver incompleto, inválido ou anunciar
/// um quadro acima do limite.
pub fn frame_len(buffer: &[u8]) -> Result<usize, DecodeError> {
    let (tag, len, rest) = Reader(buffer).header()?;
    if tag != 0x30 {
        return Err(DecodeError::Malformed);
    }
    Ok(buffer.len() - rest.len() + len)
}

/// Decodifica um único quadro BER completo dentro do perfil `LDAPv3`.
/// O chamador deve aplicar autenticação, autorização e limites de sessão.
///
/// # Errors
///
/// Retorna erro para entrada incompleta, inválida, excessiva ou fora do perfil.
/// Bytes após o quadro também são rejeitados.
pub fn decode(frame: &[u8]) -> Result<Message<'_>, DecodeError> {
    if frame.len() > MAX_FRAME_LEN {
        return Err(DecodeError::LimitExceeded);
    }
    let mut outer = Reader(frame);
    let body = outer.take(0x30)?;
    outer.finish()?;
    let mut body = Reader(body);
    let id = body.integer(0x02)?;
    if id == 0 {
        return Err(DecodeError::Malformed);
    }
    let (tag, value) = body.tlv().map_err(inside_frame)?;
    if let Some(tag) = body.0.first() {
        return Err(if *tag == 0xa0 {
            DecodeError::Unsupported
        } else {
            DecodeError::Malformed
        });
    }
    let mut value = Reader(value);
    let request = match tag {
        0x60 => {
            if value.integer(0x02)? != 3 {
                return Err(DecodeError::Unsupported);
            }
            let name = value.string(0x04)?;
            let (tag, password) = value.tlv().map_err(inside_frame)?;
            if tag != 0x80 {
                return Err(DecodeError::Unsupported);
            }
            Request::SimpleBind { name, password }
        }
        0x42 => Request::Unbind,
        0x63 => Request::Search(search(&mut value)?),
        _ => return Err(DecodeError::Unsupported),
    };
    value.finish()?;
    Ok(Message { id, request })
}

fn search<'a>(reader: &mut Reader<'a>) -> Result<Search<'a>, DecodeError> {
    let base = reader.string(0x04)?;
    let scope = u8::try_from(reader.integer(0x0a)?).map_err(|_| DecodeError::Malformed)?;
    if scope > 2 {
        return Err(DecodeError::Malformed);
    }
    match reader.integer(0x0a)? {
        0 => {}
        1..=3 => return Err(DecodeError::Unsupported),
        _ => return Err(DecodeError::Malformed),
    }
    let size_limit = reader.integer(0x02)?;
    let time_limit = reader.integer(0x02)?;
    let types_only = match reader.field(0x01)? {
        [0] => false,
        [0xff] => true,
        _ => return Err(DecodeError::Malformed),
    };
    let (tag, present) = reader.tlv().map_err(inside_frame)?;
    if tag != 0x87 {
        return Err(DecodeError::Unsupported);
    }
    let present = attribute(present)?;
    let encoded = reader.field(0x30)?;
    let mut selection = Reader(encoded);
    for _ in 0..MAX_ATTRIBUTES {
        if selection.0.is_empty() {
            break;
        }
        let name = selection.field(0x04)?;
        if name != b"*" {
            attribute(name)?;
        }
    }
    if !selection.0.is_empty() {
        return Err(DecodeError::LimitExceeded);
    }
    let attributes = AttributeSelection { encoded };
    Ok(Search {
        base,
        scope,
        size_limit,
        time_limit,
        types_only,
        present,
        attributes,
    })
}

pub(crate) fn attribute(value: &[u8]) -> Result<&str, DecodeError> {
    // Validação estrutural. O schema decidirá quais nomes e opções existem.
    if value.is_empty()
        || !value
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || b".-;".contains(b))
    {
        return Err(DecodeError::Malformed);
    }
    std::str::from_utf8(value).map_err(|_| DecodeError::Malformed)
}

fn inside_frame(error: DecodeError) -> DecodeError {
    match error {
        DecodeError::Incomplete => DecodeError::Malformed,
        other => other,
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn header(&self) -> Result<(u8, usize, &'a [u8]), DecodeError> {
        let [tag, first, rest @ ..] = self.0 else {
            return Err(DecodeError::Incomplete);
        };
        let (len, rest) = match *first {
            0..=127 => (usize::from(*first), rest),
            0x81..=0x84 => {
                let count = usize::from(*first & 0x7f);
                let (bytes, rest) = rest
                    .split_at_checked(count)
                    .ok_or(DecodeError::Incomplete)?;
                let len = bytes
                    .iter()
                    .fold(0u32, |value, byte| (value << 8) | u32::from(*byte));
                (
                    usize::try_from(len).map_err(|_| DecodeError::LimitExceeded)?,
                    rest,
                )
            }
            0x80 | 0xff => return Err(DecodeError::Malformed),
            _ => return Err(DecodeError::LimitExceeded),
        };
        let header_len = self.0.len() - rest.len();
        if len > MAX_FRAME_LEN - header_len {
            return Err(DecodeError::LimitExceeded);
        }
        Ok((*tag, len, rest))
    }

    fn tlv(&mut self) -> Result<(u8, &'a [u8]), DecodeError> {
        let (tag, len, rest) = self.header()?;
        let (value, rest) = rest.split_at_checked(len).ok_or(DecodeError::Incomplete)?;
        self.0 = rest;
        Ok((tag, value))
    }

    fn take(&mut self, expected: u8) -> Result<&'a [u8], DecodeError> {
        let (tag, value) = self.tlv()?;
        if tag != expected {
            return Err(DecodeError::Malformed);
        }
        Ok(value)
    }

    fn field(&mut self, expected: u8) -> Result<&'a [u8], DecodeError> {
        self.take(expected).map_err(inside_frame)
    }

    fn integer(&mut self, tag: u8) -> Result<i32, DecodeError> {
        let bytes = self.field(tag)?;
        let [first, rest @ ..] = bytes else {
            return Err(DecodeError::Malformed);
        };
        if bytes.len() > 4
            || first & 0x80 != 0
            || (*first == 0 && rest.first().is_some_and(|b| b & 0x80 == 0))
        {
            return Err(DecodeError::Malformed);
        }
        Ok(bytes
            .iter()
            .fold(0i32, |value, byte| (value << 8) | i32::from(*byte)))
    }

    fn string(&mut self, tag: u8) -> Result<&'a str, DecodeError> {
        std::str::from_utf8(self.field(tag)?).map_err(|_| DecodeError::Malformed)
    }

    fn finish(&self) -> Result<(), DecodeError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(DecodeError::Malformed)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIND: &[u8] = b"\x30\x0c\x02\x01\x01\x60\x07\x02\x01\x03\x04\x00\x80\x00";
    const SEARCH: &[u8] = b"\x30\x3b\x02\x01\x02\x63\x36\x04\x00\x0a\x01\x00\x0a\x01\x00\x02\x01\x00\x02\x01\x00\x01\x01\x00\x87\x0bobjectClass\x30\x16\x04\x14supportedLDAPVersion";

    #[test]
    fn decodes_bind_search_and_unbind() {
        let bind = decode(BIND).unwrap();
        assert_eq!(bind.id, 1);
        assert!(matches!(
            bind.request,
            Request::SimpleBind {
                name: "",
                password: []
            }
        ));
        let query = decode(SEARCH).unwrap();
        assert_eq!(query.id, 2);
        let Request::Search(query) = query.request else {
            panic!("esperava busca");
        };
        assert_eq!(
            (query.base, query.scope, query.present),
            ("", 0, "objectClass")
        );
        assert_eq!(
            query.attributes.iter().collect::<Vec<_>>(),
            ["supportedLDAPVersion"]
        );
        assert!(matches!(
            decode(b"\x30\x05\x02\x01\x03\x42\x00").unwrap().request,
            Request::Unbind
        ));
    }

    #[test]
    fn rejects_truncation_trailing_data_and_invalid_values() {
        for end in 0..SEARCH.len() {
            assert_eq!(decode(&SEARCH[..end]).err(), Some(DecodeError::Incomplete));
        }
        let mut frame = BIND.to_vec();
        frame.push(0);
        assert_eq!(decode(&frame).err(), Some(DecodeError::Malformed));
        assert_eq!(decode(b"\x30\x80").err(), Some(DecodeError::Malformed));
        assert_eq!(
            decode(b"\x30\x05\x02\x01\x00\x42\x00").err(),
            Some(DecodeError::Malformed)
        );
        assert_eq!(
            decode(b"\x30\x05\x02\x01\x01\x42\x01").err(),
            Some(DecodeError::Malformed)
        );
        assert_eq!(
            decode(b"\x30\x82\x3f\xfc").err(),
            Some(DecodeError::Incomplete)
        );
        assert_eq!(
            decode(b"\x30\x82\x40\x01").err(),
            Some(DecodeError::LimitExceeded)
        );
    }

    #[test]
    fn reads_frame_boundaries_in_a_stream() {
        assert_eq!(frame_len(&BIND[..1]), Err(DecodeError::Incomplete));
        assert_eq!(frame_len(&BIND[..2]), Ok(BIND.len()));
        assert_eq!(frame_len(&[BIND, SEARCH].concat()), Ok(BIND.len()));
        assert_eq!(frame_len(b"\x30\x82\x3f\xfc"), Ok(MAX_FRAME_LEN));
        assert_eq!(
            frame_len(b"\x30\x82\x3f\xfd"),
            Err(DecodeError::LimitExceeded)
        );
        assert_eq!(frame_len(b"\x31\x00"), Err(DecodeError::Malformed));
    }

    #[test]
    fn accepts_definite_long_form_and_bounds_attribute_count() {
        let frame = [&[0x30, 0x81, BIND[1]], &BIND[2..]].concat();
        assert!(decode(&frame).is_ok());

        let mut frame = SEARCH[..39].to_vec();
        frame[38] = 99;
        for _ in 0..33 {
            frame.extend_from_slice(b"\x04\x01*");
        }
        // Use valid long-form lengths for the two enclosing values.
        frame.splice(5..6, [0x81, 131]);
        frame.splice(1..2, [0x81, 137]);
        assert_eq!(decode(&frame).err(), Some(DecodeError::LimitExceeded));
    }

    #[test]
    fn rejects_unnegotiated_controls_authentication_and_filters() {
        let mut frame = BIND.to_vec();
        frame[9] = 2;
        assert_eq!(decode(&frame).err(), Some(DecodeError::Unsupported));
        frame[9] = 3;
        frame[12] = 0xa3;
        assert_eq!(decode(&frame).err(), Some(DecodeError::Unsupported));
        let mut frame = SEARCH.to_vec();
        frame[24] = 0xa3;
        assert_eq!(decode(&frame).err(), Some(DecodeError::Unsupported));
        assert_eq!(
            decode(b"\x30\x07\x02\x01\x03\x42\x00\xa0\x00").err(),
            Some(DecodeError::Unsupported)
        );
    }
}
