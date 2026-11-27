#![forbid(unsafe_code)]
//! Adaptador de operações de diretório para uma futura sessão `LDAPv3`.

/// Porta LDAP cleartext/StartTLS padrão.
pub const LDAP_PORT: u16 = 389;
/// Porta LDAP sobre TLS padrão.
pub const LDAPS_PORT: u16 = 636;

/// Reexporta o identificador de request usado pelos demais contratos Pegasus.
pub use pegasus_protocol::RequestId;

/// Operações LDAP previstas pelo serviço.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LdapOperation {
    Bind,
    Search,
    Modify,
    Add,
    Delete,
    Compare,
    Extended,
}

/// A crate ainda não processa mensagens ou estabelece TLS.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NotImplemented;

use pegasus_core::{
    Directory, DirectoryAudit, DirectoryError, DirectoryRequest, DirectoryResponse,
    domain::AccountName,
};

/// Operações LDAP tipadas do perfil inicial de diretório.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LdapDirectoryRequest<'a> {
    /// Busca pontual no escopo base, com seleção de nome de apresentação.
    SearchBase,
    /// Compara o valor do nome de apresentação.
    CompareDisplayName(&'a str),
    /// Cria uma entrada com nome de apresentação.
    Add(&'a str),
    /// Substitui o nome de apresentação.
    ReplaceDisplayName(&'a str),
    /// Exclui a entrada.
    Delete,
}

/// Códigos LDAP de erro usados pelo adaptador, em sua representação numérica.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum LdapResultCode {
    /// Falha interna de auditoria.
    Unavailable = 52,
    /// Valor fora da sintaxe aceita.
    InvalidAttributeSyntax = 21,
    /// Entrada não encontrada.
    NoSuchObject = 32,
    /// Identidade ou papel insuficiente para a operação.
    InsufficientAccessRights = 50,
    /// Nome já ocupado no diretório.
    EntryAlreadyExists = 68,
}

impl From<DirectoryError> for LdapResultCode {
    fn from(error: DirectoryError) -> Self {
        match error {
            DirectoryError::AccessDenied => Self::InsufficientAccessRights,
            DirectoryError::NotFound => Self::NoSuchObject,
            DirectoryError::AlreadyExists => Self::EntryAlreadyExists,
            DirectoryError::InvalidAttribute => Self::InvalidAttributeSyntax,
            DirectoryError::AuditUnavailable => Self::Unavailable,
        }
    }
}

/// Despacha uma operação LDAP tipada para o diretório Pegasus.
///
/// O adaptador de sessão confiável fornece a identidade autenticada e o alvo já
/// resolvido no domínio. Estes parâmetros não podem vir diretamente do cliente.
///
/// # Errors
///
/// Retorna o código LDAP correspondente a uma recusa ou falha do diretório.
pub fn dispatch(
    directory: &mut Directory,
    request_id: RequestId,
    authenticated_actor: Option<&AccountName>,
    target: &AccountName,
    request: LdapDirectoryRequest<'_>,
    audit: impl FnOnce(DirectoryAudit<'_>) -> bool,
) -> Result<DirectoryResponse, LdapResultCode> {
    let request = match request {
        LdapDirectoryRequest::SearchBase => DirectoryRequest::Read,
        LdapDirectoryRequest::CompareDisplayName(value) => DirectoryRequest::Compare(value),
        LdapDirectoryRequest::Add(value) => DirectoryRequest::Add(value),
        LdapDirectoryRequest::ReplaceDisplayName(value) => DirectoryRequest::Modify(value),
        LdapDirectoryRequest::Delete => DirectoryRequest::Delete,
    };
    directory
        .execute(request_id, authenticated_actor, target, request, audit)
        .map_err(Into::into)
}
