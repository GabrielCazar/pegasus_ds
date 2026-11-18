#![forbid(unsafe_code)]
//! Configuração e pontos de extensão da integração opcional com `CarlIO`.

use core::fmt;

/// Opções opt-in para interfaces locais de integração.
// Quatro flags independentes refletem as chaves públicas do contrato de config.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct IntegrationConfig {
    /// Cache de resolução de nomes oferecido pelo kernel.
    pub kernel_dir_cache: bool,
    /// Backend NSS via socket local.
    pub nss_backend: bool,
    /// Autenticação delegada via integração PAM.
    pub pam_hook: bool,
    /// Encaminhamento de eventos ao auditor do kernel.
    pub audit_bridge: bool,
}

/// Erro ao interpretar o bloco de integração.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfigError {
    MissingValue,
    InvalidBoolean,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid integration config: {self:?}")
    }
}
impl std::error::Error for ConfigError {}

impl IntegrationConfig {
    /// Interpreta os quatro booleanos do bloco TOML `[integration]` sem aceitar
    /// opções desconhecidas como sinal de habilitação.
    ///
    /// # Errors
    ///
    /// Retorna [`ConfigError::InvalidBoolean`] se algum valor reconhecido não
    /// for `true` ou `false`.
    pub fn parse_block(input: &str) -> Result<Self, ConfigError> {
        let mut result = Self::default();
        for line in input.lines() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() || line == "[integration]" {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let parsed = match value.trim() {
                "true" => true,
                "false" => false,
                _ => return Err(ConfigError::InvalidBoolean),
            };
            match key.trim() {
                "kernel_dir_cache" => result.kernel_dir_cache = parsed,
                "nss_backend" => result.nss_backend = parsed,
                "pam_hook" => result.pam_hook = parsed,
                "audit_bridge" => result.audit_bridge = parsed,
                _ => {}
            }
        }
        Ok(result)
    }
}

/// Erro de atualização do cache de diretório.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirCacheError {
    Unavailable,
    Rejected,
}

/// Indica se o dado foi entregue ao backend integrado ou ficou apenas local.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublishOutcome {
    Integrated,
    StandaloneFallback,
}

/// Interface isolada do cache opcional no kernel.
pub trait DirCacheBackend: Send + Sync {
    /// Publica uma associação validada nome → identificador opaco.
    ///
    /// # Errors
    ///
    /// Retorna [`DirCacheError`] se o canal estiver indisponível ou rejeitar o dado.
    fn publish(&self, name: &str, id: u64) -> Result<(), DirCacheError>;
}

/// Backend padrão sem integração; descarta associações de cache com sucesso.
#[derive(Clone, Copy, Debug, Default)]
pub struct NullBackend;
impl DirCacheBackend for NullBackend {
    fn publish(&self, _name: &str, _id: u64) -> Result<(), DirCacheError> {
        Ok(())
    }
}

/// Adaptador reservado ao canal oficial do `CarlIO`. Falha fechado até existir contrato.
#[derive(Clone, Copy, Debug, Default)]
pub struct CarlioDirCacheBackend;
impl DirCacheBackend for CarlioDirCacheBackend {
    fn publish(&self, _name: &str, _id: u64) -> Result<(), DirCacheError> {
        Err(DirCacheError::Unavailable)
    }
}

/// Seleciona cache com fallback seguro quando o backend integrado não está disponível.
///
/// # Errors
///
/// Retorna o erro do backend nulo se até o fallback local não puder aceitar o dado.
pub fn publish_with_fallback(
    config: IntegrationConfig,
    integrated: &dyn DirCacheBackend,
    null: &dyn DirCacheBackend,
    name: &str,
    id: u64,
) -> Result<PublishOutcome, DirCacheError> {
    if config.kernel_dir_cache && integrated.publish(name, id).is_ok() {
        return Ok(PublishOutcome::Integrated);
    }
    null.publish(name, id)
        .map(|()| PublishOutcome::StandaloneFallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_standalone() {
        assert_eq!(
            IntegrationConfig::default(),
            IntegrationConfig {
                kernel_dir_cache: false,
                nss_backend: false,
                pam_hook: false,
                audit_bridge: false,
            }
        );
    }

    #[test]
    fn parses_opt_in_flags_and_comments() {
        let parsed = IntegrationConfig::parse_block("[integration]\nkernel_dir_cache = true # opt in\nnss_backend = false\npam_hook = true\naudit_bridge = false").unwrap();
        assert!(parsed.kernel_dir_cache && parsed.pam_hook);
        assert!(!parsed.nss_backend && !parsed.audit_bridge);
    }

    #[test]
    fn invalid_value_is_rejected() {
        assert_eq!(
            IntegrationConfig::parse_block("pam_hook = yes"),
            Err(ConfigError::InvalidBoolean)
        );
    }

    #[test]
    fn unavailable_kernel_backend_falls_back() {
        assert_eq!(
            publish_with_fallback(
                IntegrationConfig {
                    kernel_dir_cache: true,
                    ..IntegrationConfig::default()
                },
                &CarlioDirCacheBackend,
                &NullBackend,
                "alice",
                10
            ),
            Ok(PublishOutcome::StandaloneFallback)
        );
    }
}
