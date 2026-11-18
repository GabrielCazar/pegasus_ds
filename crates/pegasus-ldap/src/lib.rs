#![forbid(unsafe_code)]
//! Fronteira planejada para `LDAPv3` e transporte TLS.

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
