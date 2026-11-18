#![forbid(unsafe_code)]
//! Fronteira interna para a ABI do sistema hospedeiro.
//!
//! Esta primeira versão descreve capacidades e seleção do backend. Não invoca
//! syscalls: isso requer uma especificação versionada e validada da ABI `CarlIO`.

use core::fmt;

/// Versão solicitada do contrato syscall do kernel.
pub const REQUIRED_CARLIO_ABI: AbiVersion = AbiVersion { major: 1, minor: 0 };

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
    }
}
