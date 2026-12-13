//! Codificação BER de respostas LDAP, independente de sessão e diretório.

use crate::wire::{MAX_ATTRIBUTES, MAX_FRAME_LEN, attribute};

/// Códigos de resultado usados pelo perfil inicial do serviço.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ResultCode {
    /// Operação concluída.
    Success = 0,
    /// Erro interno de operação.
    OperationsError = 1,
    /// Violação do protocolo.
    ProtocolError = 2,
    /// Prazo de busca excedido.
    TimeLimitExceeded = 3,
    /// Limite de entradas excedido.
    SizeLimitExceeded = 4,
    /// Método de autenticação indisponível.
    AuthMethodNotSupported = 7,
    /// É necessário autenticar a sessão.
    StrongerAuthRequired = 8,
    /// DN base inexistente.
    NoSuchObject = 32,
    /// DN sintaticamente inválido.
    InvalidDnSyntax = 34,
    /// Credencial recusada.
    InvalidCredentials = 49,
    /// Operação não autorizada.
    InsufficientAccessRights = 50,
    /// Serviço temporariamente indisponível.
    Unavailable = 52,
    /// O serviço recusou executar a operação.
    UnwillingToPerform = 53,
}

/// Atributo previamente autorizado e selecionado pela camada de diretório.
pub struct PartialAttribute<'a> {
    /// Nome ou OID escolhido pelo schema.
    pub description: &'a str,
    /// Valores binários. Uma lista vazia permite responder a `typesOnly`.
    pub values: &'a [&'a [u8]],
}

/// Respostas do perfil inicial. Unbind encerra o transporte sem resposta.
#[derive(Clone, Copy)]
pub enum Response<'a> {
    /// Conclusão do Bind simples, sem credenciais de servidor.
    Bind(ResultCode),
    /// Entrada e atributos já filtrados e autorizados. O DN já deve estar em forma LDAP.
    SearchEntry {
        /// DN da entrada encontrada.
        dn: &'a str,
        /// Atributos a devolver, sem duplicatas semânticas.
        attributes: &'a [PartialAttribute<'a>],
    },
    /// Conclusão da busca após zero ou mais entradas.
    SearchDone(ResultCode),
}

/// Falhas de codificação de respostas no perfil LDAP.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EncodeError {
    /// Identificador zero ou negativo, reservado ou inválido para uma resposta.
    InvalidMessageId,
    /// O nome de um atributo viola a validação estrutural do perfil.
    InvalidAttribute,
    /// Quadro acima de 16 KiB ou entrada com mais de 32 atributos.
    LimitExceeded,
}

/// Codifica uma resposta no buffer fixo e retorna a região que compõe o quadro.
///
/// O identificador deve corresponder ao da requisição e ser positivo. Bind e
/// término de busca usam DN correspondente e diagnóstico vazios. Somente o
/// chamador avalia autenticação, ACLs e seleção de dados.
///
/// # Errors
///
/// Recusa ID inválido, descrição estruturalmente inválida ou quadro acima
/// dos limites. Em erro o buffer pode conter bytes parciais e deve ser descartado.
pub fn encode_response<'a>(
    id: i32,
    response: Response<'_>,
    buffer: &'a mut [u8; MAX_FRAME_LEN],
) -> Result<&'a [u8], EncodeError> {
    if id <= 0 {
        return Err(EncodeError::InvalidMessageId);
    }
    let mut writer = Writer {
        buffer,
        start: MAX_FRAME_LEN,
    };
    match response {
        Response::Bind(code) => writer.result(0x61, code)?,
        Response::SearchDone(code) => writer.result(0x65, code)?,
        Response::SearchEntry { dn, attributes } => writer.entry(dn, attributes)?,
    }
    let id_bytes = id.to_be_bytes();
    let mut significant = id_bytes.as_slice();
    while let [0, next, ..] = significant {
        if *next >= 0x80 {
            break; // O zero mantém o inteiro BER positivo.
        }
        significant = &significant[1..];
    }
    writer.field(0x02, significant)?;
    writer.header(0x30, MAX_FRAME_LEN - writer.start)?;
    Ok(&writer.buffer[writer.start..])
}

// Escreve do fim para o começo. O comprimento de cada contêiner passa a ser
// conhecido assim que seu conteúdo termina, sem cópia nem alocação dinâmica.
struct Writer<'a> {
    buffer: &'a mut [u8; MAX_FRAME_LEN],
    start: usize,
}

impl Writer<'_> {
    fn prepend(&mut self, value: &[u8]) -> Result<(), EncodeError> {
        let start = self
            .start
            .checked_sub(value.len())
            .ok_or(EncodeError::LimitExceeded)?;
        self.buffer[start..self.start].copy_from_slice(value);
        self.start = start;
        Ok(())
    }

    fn header(&mut self, tag: u8, length: usize) -> Result<(), EncodeError> {
        // Todo comprimento aqui foi calculado a partir de bytes já no buffer.
        let length = u16::try_from(length).map_err(|_| EncodeError::LimitExceeded)?;
        let [high, low] = length.to_be_bytes();
        match length {
            0..=127 => self.prepend(&[tag, low]),
            128..=255 => self.prepend(&[tag, 0x81, low]),
            _ => self.prepend(&[tag, 0x82, high, low]),
        }
    }

    fn field(&mut self, tag: u8, value: &[u8]) -> Result<(), EncodeError> {
        self.prepend(value)?;
        self.header(tag, value.len())
    }

    fn result(&mut self, tag: u8, code: ResultCode) -> Result<(), EncodeError> {
        let end = self.start;
        self.field(0x04, b"")?; // diagnosticMessage
        self.field(0x04, b"")?; // matchedDN
        self.field(0x0a, &[code as u8])?;
        self.header(tag, end - self.start)
    }

    fn entry(&mut self, dn: &str, attributes: &[PartialAttribute<'_>]) -> Result<(), EncodeError> {
        if attributes.len() > MAX_ATTRIBUTES {
            return Err(EncodeError::LimitExceeded);
        }
        let end = self.start;
        for item in attributes.iter().rev() {
            let attribute_end = self.start;
            let description = item.description.as_bytes();
            if description.len() > attribute_end {
                return Err(EncodeError::LimitExceeded);
            }
            attribute(description).map_err(|_| EncodeError::InvalidAttribute)?;
            for value in item.values.iter().rev() {
                self.field(0x04, value)?;
            }
            self.header(0x31, attribute_end - self.start)?;
            self.field(0x04, description)?;
            self.header(0x30, attribute_end - self.start)?;
        }
        self.header(0x30, end - self.start)?;
        self.field(0x04, dn.as_bytes())?;
        self.header(0x64, end - self.start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame_len;

    #[test]
    fn bind_and_search_done_match_ber_vectors() {
        let mut buffer = [0; MAX_FRAME_LEN];
        let bind = encode_response(
            128,
            Response::Bind(ResultCode::InvalidCredentials),
            &mut buffer,
        )
        .unwrap();
        assert_eq!(
            bind,
            b"\x30\x0d\x02\x02\x00\x80\x61\x07\x0a\x01\x31\x04\x00\x04\x00"
        );
        let done = encode_response(
            i32::MAX,
            Response::SearchDone(ResultCode::Success),
            &mut buffer,
        )
        .unwrap();
        assert_eq!(
            done,
            b"\x30\x0f\x02\x04\x7f\xff\xff\xff\x65\x07\x0a\x01\x00\x04\x00\x04\x00"
        );
    }

    #[test]
    fn search_entry_preserves_value_octets_and_supports_types_only() {
        let mut buffer = [0; MAX_FRAME_LEN];
        let response = Response::SearchEntry {
            dn: "cn=x",
            attributes: &[
                PartialAttribute {
                    description: "cn",
                    values: &[b"x", b"\x00\xff"],
                },
                PartialAttribute {
                    description: "sn",
                    values: &[],
                },
            ],
        };
        let entry = encode_response(1, response, &mut buffer).unwrap();
        assert_eq!(
            entry,
            b"\x30\x24\x02\x01\x01\x64\x1f\x04\x04cn=x\x30\x17\x30\x0d\x04\x02cn\x31\x07\x04\x01x\x04\x02\x00\xff\x30\x06\x04\x02sn\x31\x00"
        );
    }

    #[test]
    fn checks_exact_frame_limit_and_invalid_inputs() {
        let mut buffer = [0; MAX_FRAME_LEN];
        let dn = "x".repeat(MAX_FRAME_LEN - 17);
        let response = Response::SearchEntry {
            dn: &dn,
            attributes: &[],
        };
        let frame = encode_response(1, response, &mut buffer).unwrap();
        assert_eq!(frame.len(), MAX_FRAME_LEN);
        assert_eq!(frame_len(frame), Ok(MAX_FRAME_LEN));

        let dn = dn + "x";
        let response = Response::SearchEntry {
            dn: &dn,
            attributes: &[],
        };
        assert_eq!(
            encode_response(1, response, &mut buffer),
            Err(EncodeError::LimitExceeded)
        );
        let response = Response::SearchEntry {
            dn: "cn=x",
            attributes: &[PartialAttribute {
                description: "*",
                values: &[],
            }],
        };
        assert_eq!(
            encode_response(1, response, &mut buffer),
            Err(EncodeError::InvalidAttribute)
        );
        for id in [0, -1] {
            assert_eq!(
                encode_response(id, Response::Bind(ResultCode::Success), &mut buffer),
                Err(EncodeError::InvalidMessageId)
            );
        }
    }

    #[test]
    fn rejects_excess_attributes_before_writing_an_entry() {
        let mut buffer = [0; MAX_FRAME_LEN];
        let attributes: [_; MAX_ATTRIBUTES + 1] = std::array::from_fn(|_| PartialAttribute {
            description: "cn",
            values: &[],
        });
        let response = Response::SearchEntry {
            dn: "cn=x",
            attributes: &attributes,
        };
        assert_eq!(
            encode_response(1, response, &mut buffer),
            Err(EncodeError::LimitExceeded)
        );
    }
}
