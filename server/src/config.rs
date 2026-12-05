//! Environment-based server configuration and redacted secret wrapper.

use std::fmt;
use std::net::{AddrParseError, SocketAddr};

/// Default bind address used when `ADDR` is not set.
pub const DEFAULT_ADDR: &str = "0.0.0.0:3000";

/// Sensitive string wrapper whose `Debug` output is always redacted.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// Wrap a raw secret value.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Return the underlying secret value for authenticated API clients.
    #[allow(dead_code)]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

/// Output format for structured application logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

/// Errors returned while loading or parsing server configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("failed to load .env file: {0}")]
    Dotenv(#[from] dotenvy::Error),

    #[error("invalid ADDR '{value}': {source}")]
    InvalidAddr {
        value: String,
        #[source]
        source: AddrParseError,
    },

    #[error("invalid LOG_FORMAT '{value}', expected 'pretty' or 'json'")]
    InvalidLogFormat { value: String },
}

/// Runtime configuration loaded from environment variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub addr: SocketAddr,
    pub database_url: Option<String>,
    pub log_format: LogFormat,
    pub anthropic_api_key: Option<Secret>,
}

impl Config {
    /// Load `.env` if present (ignoring missing file) and parse environment variables.
    pub fn from_env() -> Result<Self, ConfigError> {
        match dotenvy::dotenv() {
            Ok(_) => {}
            Err(dotenvy::Error::Io(err)) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(ConfigError::Dotenv(err)),
        }

        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Parse configuration from an arbitrary variable lookup function.
    pub fn from_lookup<F>(lookup: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let raw_addr = lookup("ADDR").unwrap_or_else(|| DEFAULT_ADDR.to_owned());
        let addr = raw_addr
            .parse::<SocketAddr>()
            .map_err(|source| ConfigError::InvalidAddr {
                value: raw_addr,
                source,
            })?;

        let database_url = lookup("DATABASE_URL").filter(|v| !v.trim().is_empty());

        let log_format = match lookup("LOG_FORMAT") {
            None => LogFormat::Pretty,
            Some(value) => match value.trim().to_ascii_lowercase().as_str() {
                "pretty" => LogFormat::Pretty,
                "json" => LogFormat::Json,
                _ => return Err(ConfigError::InvalidLogFormat { value }),
            },
        };

        let anthropic_api_key = lookup("ANTHROPIC_API_KEY")
            .filter(|v| !v.trim().is_empty())
            .map(Secret::new);

        Ok(Self {
            addr,
            database_url,
            log_format,
            anthropic_api_key,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup_from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |key| map.get(key).cloned()
    }

    #[test]
    fn defaults_when_env_is_empty() {
        let cfg = Config::from_lookup(lookup_from(&[])).unwrap();
        assert_eq!(cfg.addr, DEFAULT_ADDR.parse::<SocketAddr>().unwrap());
        assert_eq!(cfg.database_url, None);
        assert_eq!(cfg.log_format, LogFormat::Pretty);
        assert_eq!(cfg.anthropic_api_key, None);
    }

    #[test]
    fn parses_all_fields_from_map() {
        let cfg = Config::from_lookup(lookup_from(&[
            ("ADDR", "127.0.0.1:8080"),
            (
                "DATABASE_URL",
                "postgres://user@localhost:5432/sound_island",
            ),
            ("LOG_FORMAT", "json"),
            ("ANTHROPIC_API_KEY", "sk-ant-test-key"),
        ]))
        .unwrap();

        assert_eq!(cfg.addr, "127.0.0.1:8080".parse::<SocketAddr>().unwrap());
        assert_eq!(
            cfg.database_url.as_deref(),
            Some("postgres://user@localhost:5432/sound_island")
        );
        assert_eq!(cfg.log_format, LogFormat::Json);
        assert_eq!(
            cfg.anthropic_api_key.as_ref().map(Secret::expose),
            Some("sk-ant-test-key")
        );
    }

    #[test]
    fn log_format_is_case_insensitive_and_trimmed() {
        let pretty = Config::from_lookup(lookup_from(&[("LOG_FORMAT", "  Pretty ")])).unwrap();
        assert_eq!(pretty.log_format, LogFormat::Pretty);

        let json = Config::from_lookup(lookup_from(&[("LOG_FORMAT", " JSON\t")])).unwrap();
        assert_eq!(json.log_format, LogFormat::Json);
    }

    #[test]
    fn empty_optional_vars_become_none() {
        let cfg = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "   "),
            ("ANTHROPIC_API_KEY", ""),
        ]))
        .unwrap();

        assert_eq!(cfg.database_url, None);
        assert_eq!(cfg.anthropic_api_key, None);
    }

    #[test]
    fn invalid_addr_returns_error() {
        let err = Config::from_lookup(lookup_from(&[("ADDR", "not-an-addr")])).unwrap_err();
        assert!(matches!(err, ConfigError::InvalidAddr { .. }));

        let empty_err = Config::from_lookup(lookup_from(&[("ADDR", "")])).unwrap_err();
        assert!(matches!(empty_err, ConfigError::InvalidAddr { .. }));
    }

    #[test]
    fn invalid_log_format_returns_error() {
        let err = Config::from_lookup(lookup_from(&[("LOG_FORMAT", "xml")])).unwrap_err();
        assert!(matches!(err, ConfigError::InvalidLogFormat { ref value } if value == "xml"));

        let empty_err = Config::from_lookup(lookup_from(&[("LOG_FORMAT", "")])).unwrap_err();
        assert!(
            matches!(empty_err, ConfigError::InvalidLogFormat { ref value } if value.is_empty())
        );
    }

    #[test]
    fn secret_and_config_debug_do_not_leak_key() {
        let raw = "sk-ant-super-secret-value";
        let secret = Secret::new(raw);
        assert_eq!(format!("{secret:?}"), "***");

        let cfg = Config::from_lookup(lookup_from(&[("ANTHROPIC_API_KEY", raw)])).unwrap();
        let debug_output = format!("{cfg:?}");
        assert!(debug_output.contains("***"));
        assert!(!debug_output.contains(raw));
    }
}
