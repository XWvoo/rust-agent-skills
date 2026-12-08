//! Patterns from the `rust-error-handling` skill, compiled and tested.
//!
//! - [`config`] is "library code": a typed `thiserror` enum callers can match on.
//! - [`app`] is "application code": `anyhow` with context on every boundary.

pub mod config {
    use std::path::{Path, PathBuf};
    use thiserror::Error;

    /// Errors from loading a [`Config`].
    #[derive(Debug, Error)]
    #[non_exhaustive]
    pub enum ConfigError {
        /// The file does not exist.
        #[error("config file not found: {}", path.display())]
        NotFound {
            /// The path that was tried.
            path: PathBuf,
        },
        /// A line is not `key = value`, or a value is out of range.
        #[error("invalid value for `{key}`: {reason}")]
        Invalid {
            /// The offending key.
            key: String,
            /// Why it was rejected.
            reason: String,
        },
        /// Any other I/O failure.
        #[error("failed to read config")]
        Io(#[source] std::io::Error),
    }

    /// A tiny `key = value` config.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Config {
        /// Number of worker threads, at least 1.
        pub workers: u32,
    }

    /// Parse config text.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Invalid`] if `workers` is missing, not a number, or 0.
    pub fn parse(text: &str) -> Result<Config, ConfigError> {
        let raw = text
            .lines()
            .filter_map(|l| l.split_once('='))
            .find(|(k, _)| k.trim() == "workers")
            .map(|(_, v)| v.trim())
            .ok_or_else(|| invalid("workers", "missing"))?;

        let workers: u32 = raw
            .parse()
            .map_err(|_| invalid("workers", "not a number"))?;
        if workers == 0 {
            return Err(invalid("workers", "must be at least 1"));
        }
        Ok(Config { workers })
    }

    /// Load and parse a config file.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::NotFound`] if the file is missing, [`ConfigError::Io`]
    /// for other read failures, or a parse error from [`parse`].
    pub fn load(path: &Path) -> Result<Config, ConfigError> {
        // Two different io::Error meanings → map explicitly instead of #[from].
        let text = std::fs::read_to_string(path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => ConfigError::NotFound {
                path: path.to_owned(),
            },
            _ => ConfigError::Io(e),
        })?;
        parse(&text)
    }

    fn invalid(key: &str, reason: &str) -> ConfigError {
        ConfigError::Invalid {
            key: key.to_owned(),
            reason: reason.to_owned(),
        }
    }
}

pub mod app {
    use anyhow::{Context, Result};
    use std::path::Path;

    /// Application-level startup: errors are reported, not matched on.
    ///
    /// # Errors
    ///
    /// Fails with a context chain if the config can't be loaded.
    pub fn start(config_path: &Path) -> Result<u32> {
        let cfg = crate::config::load(config_path)
            .with_context(|| format!("loading settings from {}", config_path.display()))?;
        Ok(cfg.workers)
    }
}

#[cfg(test)]
mod tests {
    use super::config::{self, ConfigError};
    use std::path::Path;

    #[test]
    fn parses_valid_config() {
        assert_eq!(
            config::parse("workers = 4").map(|c| c.workers).ok(),
            Some(4)
        );
    }

    #[test]
    fn callers_can_match_on_variants() {
        let err = config::parse("workers = 0").expect_err("0 workers is invalid");
        assert!(matches!(err, ConfigError::Invalid { ref key, .. } if key == "workers"));
    }

    #[test]
    fn missing_file_is_not_found_variant() {
        let err = config::load(Path::new("/definitely/not/here.conf")).expect_err("missing");
        assert!(matches!(err, ConfigError::NotFound { .. }));
    }

    #[test]
    fn app_errors_carry_context_chain() {
        let err = super::app::start(Path::new("/definitely/not/here.conf")).expect_err("missing");
        let chain = format!("{err:#}");
        assert!(chain.starts_with("loading settings from"), "{chain}");
        assert!(chain.contains("config file not found"), "{chain}");
    }
}
