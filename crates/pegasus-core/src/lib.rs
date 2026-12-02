#![forbid(unsafe_code)]
//! Núcleo userspace sem acesso direto ao sistema operacional.

pub use pegasus_domain as domain;
#[cfg(feature = "sqlite")]
pub use pegasus_storage as storage;

/// Estado de inicialização do core, sem afirmar prontidão de produção.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoreState {
    /// Serviço ainda sem armazenamento/autenticação vinculados.
    Scaffold,
}

/// Estado atual do scaffold.
#[must_use]
pub const fn state() -> CoreState {
    CoreState::Scaffold
}
