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

/// Papel provisionado pelo operador para uma identidade de diretório.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DirectoryRole {
    /// Permite leitura e comparação da própria entrada.
    #[default]
    Member,
    /// Permite leitura e comparação de qualquer entrada.
    Reader,
    /// Permite leitura e manutenção de entradas dentro do diretório.
    Administrator,
}

/// Ação sobre uma entrada do diretório.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectoryAction {
    /// Ler a entrada.
    Read,
    /// Comparar um atributo da entrada.
    Compare,
    /// Adicionar uma conta com papel inicial de membro.
    Add,
    /// Modificar atributos editáveis da entrada.
    Modify,
    /// Excluir uma conta com papel de membro.
    Delete,
}

impl DirectoryRole {
    /// Decide por ação e pelo vínculo entre a identidade e a entrada alvo.
    #[must_use]
    pub const fn allows(self, action: DirectoryAction, own_entry: bool) -> bool {
        match action {
            DirectoryAction::Read | DirectoryAction::Compare => {
                own_entry || matches!(self, Self::Reader | Self::Administrator)
            }
            DirectoryAction::Add | DirectoryAction::Modify | DirectoryAction::Delete => {
                matches!(self, Self::Administrator)
            }
        }
    }
}
