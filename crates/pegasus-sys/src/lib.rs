#![forbid(unsafe_code)]
//! Fronteira interna para a ABI do sistema hospedeiro.
//!
//! Descreve a superfície mínima do backend do kernel. A presença de um método
//! nesta trait não implica que o target atual tenha um transporte implementado;
//! adaptadores devem negociar a versão e falhar fechado para operações ausentes.

use core::fmt;

/// Versão solicitada do contrato syscall do kernel.
pub const REQUIRED_CARLIO_ABI: AbiVersion = AbiVersion { major: 1, minor: 0 };

/// Verifica a versão negociada antes de habilitar chamadas `CarlIO`.
/// A ABI mínima é 1.0; minors posteriores preservam contratos da major.
///
/// # Errors
/// Retorna [`AbiError::IncompatibleVersion`] para major diferente ou major zero.
pub fn negotiate_carlio(found: AbiVersion) -> Result<(), AbiError> {
    if found.major == REQUIRED_CARLIO_ABI.major {
        Ok(())
    } else {
        Err(AbiError::IncompatibleVersion {
            required: REQUIRED_CARLIO_ABI,
            found,
        })
    }
}

/// Versão semântica de uma ABI de kernel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AbiVersion {
    /// Mudança incompatível.
    pub major: u16,
    /// Extensões compatíveis.
    pub minor: u16,
}

/// Família de interface selecionada para o host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AbiKind {
    /// Linux usado no desenvolvimento e testes.
    Linux,
    /// Kernel `CarlIO` OS.
    Carlio,
}

/// Operações mínimas que os adaptadores devem fornecer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    /// Abertura relativa a um descritor de diretório.
    OpenAt,
    /// Leitura de descritor.
    Read,
    /// Escrita de descritor.
    Write,
    /// Sincronização durável de arquivo.
    Fsync,
    /// Socket TCP/Unix.
    Socket,
    /// Socket Unix nomeado de fluxo com `bind`, `listen`, `connect` e `accept4`.
    UnixStream,
    /// `SO_PEERCRED` com PID, UID e GID capturados no estabelecimento da conexão.
    PeerCredentials,
    /// Timeouts de leitura e escrita no socket.
    SocketTimeout,
    /// Instalação de política de sandbox.
    Sandbox,
    /// Obtenção de bytes aleatórios do kernel.
    GetRandom,
    /// Monotonic/wall clock.
    Clock,
}

/// Erro de disponibilidade ou negociação da ABI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AbiError {
    /// O backend não implementa a operação ainda.
    Unsupported(Operation),
    /// A versão negociada não atende à versão mínima.
    IncompatibleVersion {
        required: AbiVersion,
        found: AbiVersion,
    },
}

impl fmt::Display for AbiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(operation) => write!(f, "unsupported ABI operation: {operation:?}"),
            Self::IncompatibleVersion { required, found } => write!(
                f,
                "incompatible ABI version: required {}.{}, found {}.{}",
                required.major, required.minor, found.major, found.minor
            ),
        }
    }
}

impl std::error::Error for AbiError {}

/// Interface única do processo para serviços de sistema operacional.
pub trait KernelAbi: Send + Sync {
    /// Família do backend.
    fn kind(&self) -> AbiKind;
    /// Versão que o backend afirma suportar.
    fn version(&self) -> AbiVersion;
    /// Informa se a operação pode ser usada neste backend.
    fn supports(&self, operation: Operation) -> bool;
    /// Credenciais imutáveis do par, associadas à conexão aceita/conectada.
    ///
    /// # Errors
    /// Retorna `Unsupported` se o backend não implementa `SO_PEERCRED`.
    fn peer_credentials(&self, fd: i32) -> Result<PeerCredentials, AbiError>;
    /// Configura timeout finito de leitura e escrita em microssegundos.
    ///
    /// # Errors
    /// Retorna `Unsupported` se o backend não implementa opções de timeout.
    fn set_socket_timeouts(
        &self,
        fd: i32,
        read_micros: u64,
        write_micros: u64,
    ) -> Result<(), AbiError>;
}

/// Layout lógico de `struct ucred` do Linux/CarlIO (`pid_t`, `uid_t`, `gid_t`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PeerCredentials {
    pub pid: i32,
    pub uid: u32,
    pub gid: u32,
}

/// Backend de desenvolvimento Linux. Chamadas reais ainda não estão ligadas.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxAbi;

impl KernelAbi for LinuxAbi {
    fn kind(&self) -> AbiKind {
        AbiKind::Linux
    }
    fn version(&self) -> AbiVersion {
        AbiVersion { major: 0, minor: 1 }
    }
    fn supports(&self, _operation: Operation) -> bool {
        false
    }
    fn peer_credentials(&self, _fd: i32) -> Result<PeerCredentials, AbiError> {
        Err(AbiError::Unsupported(Operation::PeerCredentials))
    }
    fn set_socket_timeouts(
        &self,
        _fd: i32,
        _read_micros: u64,
        _write_micros: u64,
    ) -> Result<(), AbiError> {
        Err(AbiError::Unsupported(Operation::SocketTimeout))
    }
}

/// Backend `CarlIO`; requer negociação com a ABI do kernel no runtime.
#[derive(Clone, Copy, Debug, Default)]
pub struct CarlioAbi;

impl KernelAbi for CarlioAbi {
    fn kind(&self) -> AbiKind {
        AbiKind::Carlio
    }
    fn version(&self) -> AbiVersion {
        AbiVersion { major: 0, minor: 0 }
    }
    fn supports(&self, _operation: Operation) -> bool {
        false
    }
    fn peer_credentials(&self, _fd: i32) -> Result<PeerCredentials, AbiError> {
        Err(AbiError::Unsupported(Operation::PeerCredentials))
    }
    fn set_socket_timeouts(
        &self,
        _fd: i32,
        _read_micros: u64,
        _write_micros: u64,
    ) -> Result<(), AbiError> {
        Err(AbiError::Unsupported(Operation::SocketTimeout))
    }
}

/// Detecta o backend que corresponde ao target de compilação.
#[must_use]
pub const fn for_current_target() -> AbiKind {
    if cfg!(target_os = "carlio") {
        AbiKind::Carlio
    } else {
        AbiKind::Linux
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backends_fail_closed_until_implemented() {
        assert!(!LinuxAbi.supports(Operation::Socket));
        assert!(!CarlioAbi.supports(Operation::Sandbox));
        assert_eq!(CarlioAbi.version(), AbiVersion { major: 0, minor: 0 });
        assert_eq!(
            CarlioAbi.peer_credentials(3),
            Err(AbiError::Unsupported(Operation::PeerCredentials))
        );
    }

    #[test]
    fn version_negotiation_accepts_compatible_minor_and_rejects_other_major() {
        assert_eq!(negotiate_carlio(AbiVersion { major: 1, minor: 0 }), Ok(()));
        assert_eq!(negotiate_carlio(AbiVersion { major: 1, minor: 4 }), Ok(()));
        assert_eq!(
            negotiate_carlio(AbiVersion { major: 2, minor: 0 }),
            Err(AbiError::IncompatibleVersion {
                required: REQUIRED_CARLIO_ABI,
                found: AbiVersion { major: 2, minor: 0 },
            })
        );
    }
}
