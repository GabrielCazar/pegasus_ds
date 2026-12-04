#![forbid(unsafe_code)]
//! Enquadramento e codificação BER de um subconjunto `LDAPv3`.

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

/// Marcador legado da API inicial, mantido para compatibilidade de código-fonte.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NotImplemented;

mod framing;
mod response;
mod wire;

pub use framing::{FrameError, read_frame};
pub use response::{EncodeError, PartialAttribute, Response, ResultCode, encode_response};
pub use wire::{
    AttributeSelection, DecodeError, MAX_FRAME_LEN, Message, Request, Search, decode, frame_len,
};
