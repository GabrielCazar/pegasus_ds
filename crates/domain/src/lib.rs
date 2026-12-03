#![forbid(unsafe_code)]
//! Tipos iniciais do domínio de identidades Pegasus.

use core::fmt;

/// Nome canônico local de uma identidade, sem credenciais ou atributos pessoais.
#[derive(Clone, Eq, Hash, PartialEq)]
pub struct AccountName(String);

/// Erros ao criar um nome de conta.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccountNameError {
    /// O nome está vazio ou contém apenas espaços ASCII.
    Empty,
    /// O nome excede o limite de bytes definido para a fase inicial.
    TooLong,
    /// O nome contém controle ASCII ou separadores de caminho.
    InvalidCharacter,
}

impl AccountName {
    /// Cria um nome após validações sintáticas conservadoras.
    ///
    /// Esta validação não substitui normalização Unicode nem as regras finais
    /// de identificadores LDAP, que serão definidas na fase de protocolo.
    ///
    /// # Errors
    ///
    /// Retorna [`AccountNameError`] quando o nome está vazio, excede o limite
    /// definido ou contém caracteres de controle/separadores de caminho.
    pub fn parse(value: impl Into<String>) -> Result<Self, AccountNameError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(AccountNameError::Empty);
        }
        if value.len() > 128 {
            return Err(AccountNameError::TooLong);
        }
        if value
            .chars()
            .any(|ch| ch.is_ascii_control() || ch == '/' || ch == '\\')
        {
            return Err(AccountNameError::InvalidCharacter);
        }
        Ok(Self(value))
    }

    /// Retorna o valor original já validado sintaticamente.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AccountName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("AccountName").field(&self.0).finish()
    }
}

/// Identificador estável de um objeto em uma instância do diretório.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectId(i64);

impl ObjectId {
    /// Valida um identificador serializado.
    #[must_use]
    pub const fn new(value: i64) -> Option<Self> {
        if value > 0 { Some(Self(value)) } else { None }
    }

    /// Retorna a representação persistida.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }
}

/// Nome de login ou de grupo, canônico e com alfabeto ASCII limitado.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DirectoryName(String);

impl DirectoryName {
    /// Canonicaliza letras ASCII. Aceita 1–64 caracteres alfanuméricos,
    /// pontos, hífens e sublinhados, começando por letra ou dígito.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let mut bytes = value.bytes();
        if value.len() > 64
            || !bytes.next()?.is_ascii_alphanumeric()
            || !bytes.all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
        {
            return None;
        }
        Some(Self(value.to_ascii_lowercase()))
    }

    /// Retorna o nome canônico.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Papel administrativo atribuído pela política local.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    /// Pode consultar a própria identidade ativa.
    Member,
    /// Pode consultar o diretório e gerenciar membros e grupos.
    Operator,
}

/// Campos de perfil aceitos pelo schema. Credenciais têm armazenamento separado.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttributeKey {
    /// Nome exibido pelos clientes.
    DisplayName,
    /// Identificação organizacional informada pelo operador.
    Department,
}

/// Valor textual de perfil, omitido de representações de diagnóstico.
#[derive(Clone, Eq, PartialEq)]
pub struct AttributeValue(String);

impl AttributeValue {
    /// Aceita texto não vazio, com até 256 bytes e sem caracteres de controle.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        if value.len() > 256 || value.chars().any(char::is_control) {
            return None;
        }
        let value = value.trim();
        if value.is_empty() {
            return None;
        }
        Some(Self(value.to_owned()))
    }

    /// Retorna o texto validado.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Perfil de uma identidade do diretório.
pub struct Identity {
    /// Identificador estável da identidade.
    pub id: ObjectId,
    /// Nome canônico de login.
    pub name: DirectoryName,
    /// Papel administrativo.
    pub role: Role,
    /// Estado atual.
    pub active: bool,
    /// Campos de perfil presentes.
    pub attributes: Vec<(AttributeKey, AttributeValue)>,
}

/// Grupo do diretório com associações diretas.
pub struct Group {
    /// Identificador estável do grupo.
    pub id: ObjectId,
    /// Nome canônico do grupo.
    pub name: DirectoryName,
    /// IDs dos membros, incluindo associações preservadas de identidades inativas.
    pub members: Vec<ObjectId>,
}

/// Escopo de acesso calculado a partir da operação e do alvo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    /// Leitura da identidade indicada.
    ReadIdentity(ObjectId),
    /// Consulta de grupo ou alteração do diretório.
    OperateDirectory,
}

/// Avalia o acesso de um ator autenticado a partir do estado persistido.
#[must_use]
pub fn permits(actor: ObjectId, role: Role, active: bool, access: Access) -> bool {
    active && (role == Role::Operator || access == Access::ReadIdentity(actor))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorization_matrix_rejects_inactive_actors_and_cross_account_reads() {
        let actor = ObjectId::new(1).unwrap();
        for target in [
            actor,
            ObjectId::new(2).unwrap(),
            ObjectId::new(i64::MAX).unwrap(),
        ] {
            let read = Access::ReadIdentity(target);
            for role in [Role::Member, Role::Operator] {
                assert!(!permits(actor, role, false, read));
                assert!(!permits(actor, role, false, Access::OperateDirectory));
            }
            assert!(permits(actor, Role::Operator, true, read));
            assert_eq!(permits(actor, Role::Member, true, read), target == actor);
        }
        assert!(permits(
            actor,
            Role::Operator,
            true,
            Access::OperateDirectory
        ));
        assert!(!permits(
            actor,
            Role::Member,
            true,
            Access::OperateDirectory
        ));
    }

    #[test]
    fn canonical_names_are_idempotent_and_respect_byte_limits() {
        for size in 1..=66 {
            let name = "A".repeat(size);
            match DirectoryName::parse(&name) {
                Some(canonical) => {
                    assert!(size <= 64);
                    assert_eq!(canonical.as_str(), name.to_ascii_lowercase());
                    assert_eq!(DirectoryName::parse(canonical.as_str()), Some(canonical));
                }
                None => assert!(size > 64),
            }
        }
        assert_eq!(
            AttributeValue::parse(&"á".repeat(128))
                .unwrap()
                .as_str()
                .len(),
            256
        );
        assert!(AttributeValue::parse(&"á".repeat(129)).is_none());
    }

    #[test]
    fn account_name_reports_typed_validation_errors() {
        assert_eq!(AccountName::parse("  "), Err(AccountNameError::Empty));
        assert_eq!(
            AccountName::parse("a".repeat(129)),
            Err(AccountNameError::TooLong)
        );
        assert_eq!(
            AccountName::parse("a/b"),
            Err(AccountNameError::InvalidCharacter)
        );
        let name = AccountName::parse("A".repeat(128)).unwrap();
        assert_eq!(name.as_str().len(), 128);
    }

    #[test]
    fn validates_names_attributes_and_ids() {
        assert_eq!(
            DirectoryName::parse("Alice-01.Example").unwrap().as_str(),
            "alice-01.example"
        );
        for invalid in ["", "_alice", "a/b", "a b", "á", "a\n"] {
            assert!(DirectoryName::parse(invalid).is_none());
        }
        assert!(DirectoryName::parse(&"a".repeat(65)).is_none());
        assert_eq!(
            AttributeValue::parse("  Pesquisa ").unwrap().as_str(),
            "Pesquisa"
        );
        for invalid in ["", "a\0b", &"á".repeat(129)] {
            assert!(AttributeValue::parse(invalid).is_none());
        }
        assert!(ObjectId::new(0).is_none());
        assert!(ObjectId::new(-1).is_none());
    }
}
