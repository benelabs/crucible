//! CONFIG APPROACH: Option A — layered config crate
//! Rationale: Using the `config` crate provides a robust, layered approach where environment-specific
//! defaults are cleanly defined in TOML files, while sensitive secrets and infrastructure-specific
//! overrides are passed securely via environment variables. This prevents environment variable sprawl,
//! ensures typed nested structures, and makes local development frictionless without compromising
//! production security.
//!
//! - [`AppConfig`] — hot-reloadable runtime configuration, loaded via the layered config crate.
//! - [`reload`] — [`ConfigManager`] and Axum handlers for live config updates.

use config::{
    Config as ConfigBuilder, Environment as ConfigEnvironment, File, FileFormat, Map, Value,
    ValueKind,
};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use url::Url;

pub mod cors;
pub mod database;
pub mod error;
pub mod observability;
pub mod redis;
pub mod reload;
pub mod sanitize;
pub mod server;

#[cfg(test)]
mod tests;

pub use cors::CorsConfig;
pub use database::DatabaseConfig;
pub use error::ConfigError;
pub use observability::ObservabilityConfig;
pub use redis::RedisConfig;
pub use sanitize::{sanitize, SanitizedConfig};
pub use server::ServerConfig;

use crate::services::sandbox::SandboxLimits;

/// The execution environment of the application.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Environment {
    Development,
    Staging,
    Production,
}

impl FromStr for Environment {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "development" | "dev" => Ok(Environment::Development),
            "staging" | "stg" => Ok(Environment::Staging),
            "production" | "prod" => Ok(Environment::Production),
            _ => Err(format!("Unknown environment: {}", s)),
        }
    }
}

impl Environment {
    /// Returns the string representation of the environment.
    pub fn as_str(&self) -> &'static str {
        match self {
            Environment::Development => "development",
            Environment::Staging => "staging",
            Environment::Production => "production",
        }
    }

    /// Loads the environment from the `APP_ENV` environment variable.
    /// Defaults to `Development` if the variable is missing or unparseable.
    pub fn from_env() -> Self {
        match std::env::var("APP_ENV") {
            Ok(val) => match Environment::from_str(&val) {
                Ok(env) => env,
                Err(e) => {
                    tracing::warn!("Failed to parse APP_ENV: {}. Defaulting to Development.", e);
                    Environment::Development
                }
            },
            Err(_) => {
                tracing::warn!("APP_ENV environment variable not set. Defaulting to Development.");
                Environment::Development
            }
        }
    }
}

/// The root configuration object.
///
/// **Usage Pattern:**
/// `AppConfig::load` should be called exactly once during application startup.
/// The resulting configuration should be wrapped in an `std::sync::Arc<AppConfig>` and
/// shared across the application state to ensure consistent configuration reads without
/// cloning large structs or repeatedly parsing environments.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub observability: ObservabilityConfig,
    #[serde(default)]
    pub cors: CorsConfig,
    /// Validated execution limits for the contract sandbox.
    #[serde(default)]
    pub sandbox: SandboxLimits,
}

// Deterministic fallback for tests and tooling. Production code loads config
// explicitly through `load`, which honours environment overrides.
impl Default for AppConfig {
    fn default() -> Self {
        Self::load_with_environment_source(Environment::Development, Some(Map::new()))
            .expect("Failed to load default configuration")
    }
}

impl AppConfig {
    /// Loads the configuration by layering default settings, environment-specific
    /// settings, and finally environment variable overrides.
    pub fn load(env: Environment) -> Result<Self, ConfigError> {
        Self::load_with_environment_source(env, None)
    }

    /// Loads the embedded configuration while ignoring the ambient `APP_*` variables.
    ///
    /// Tests that only need the layered defaults use this: other tests mutate the process
    /// environment concurrently, which would otherwise leak into their assertions.
    #[cfg(test)]
    pub(crate) fn load_isolated(env: Environment) -> Result<Self, ConfigError> {
        Self::load_with_environment_source(env, Some(Map::new()))
    }

    fn load_with_environment_source(
        env: Environment,
        environment_source: Option<Map<String, String>>,
    ) -> Result<Self, ConfigError> {
        // Embed the TOML files into the binary to avoid distributing config files in production.
        let default_config = include_str!("defaults/default.toml");

        let env_config = match env {
            Environment::Development => include_str!("defaults/development.toml"),
            Environment::Staging => include_str!("defaults/staging.toml"),
            Environment::Production => include_str!("defaults/production.toml"),
        };

        let mut environment = ConfigEnvironment::with_prefix("APP")
            .prefix_separator("_")
            .separator("__");
        if let Some(source) = environment_source {
            environment = environment.source(Some(source));
        }

        let builder = ConfigBuilder::builder()
            // 1. Base configuration defaults
            .add_source(File::from_str(default_config, FileFormat::Toml))
            // 2. Environment-specific overrides
            .add_source(File::from_str(env_config, FileFormat::Toml))
            // 3. Environment variables (e.g., APP_DATABASE__URL overrides database.url).
            //    `config` falls back to using `separator` as the prefix separator, so the
            //    single-underscore prefix separator must be stated explicitly.
            .add_source(environment);

        let config_result = builder
            .build()
            .map_err(|error| ConfigError::LoadError(error.to_string()))?;
        let mut root = config_result
            .try_deserialize::<Map<String, Value>>()
            .map_err(|error| ConfigError::LoadError(error.to_string()))?;

        normalize_indexed_tables(&mut root);

        let app_config: AppConfig = Value::new(None, ValueKind::Table(root))
            .try_deserialize()
            .map_err(|error| ConfigError::LoadError(error.to_string()))?;

        app_config.validate(env)?;

        Ok(app_config)
    }

    /// Validates the loaded configuration according to the current environment's rules.
    fn validate(&self, env: Environment) -> Result<(), ConfigError> {
        let mut errors = Vec::new();

        if env == Environment::Production && self.server.tls.is_none() {
            errors.push(
                "TLS configuration is strictly required in the Production environment.".to_string(),
            );
        }

        if self.database.url.is_empty() {
            errors.push("Database URL cannot be empty.".to_string());
        }

        if self.redis.url.is_empty() {
            errors.push("Redis URL cannot be empty.".to_string());
        }

        if self.database.max_connections == 0 {
            errors.push("Database max_connections must be greater than 0.".to_string());
        }

        if self.redis.pool_size == 0 {
            errors.push("Redis pool_size must be greater than 0.".to_string());
        }

        if self.server.request_timeout_ms == 0 {
            errors.push("Server request_timeout_ms must be greater than 0.".to_string());
        }

        if self.server.max_connections == 0 {
            errors.push("Server max_connections must be greater than 0.".to_string());
        }

        if self.server.max_body_size == 0 {
            errors.push("Server max_body_size must be greater than 0.".to_string());
        }

        match self.observability.tracing_endpoint.as_deref() {
            None | Some("") => errors.push(
                "observability.tracing_endpoint is required; set \
                 APP_OBSERVABILITY__TRACING_ENDPOINT to an OTLP HTTP endpoint."
                    .to_string(),
            ),
            Some(endpoint) => match Url::parse(endpoint) {
                Ok(url) if matches!(url.scheme(), "http" | "https") && url.host().is_some() => {}
                _ => errors.push(
                    "observability.tracing_endpoint must be a valid HTTP(S) URL with a host."
                        .to_string(),
                ),
            },
        }

        if env == Environment::Production || env == Environment::Staging {
            if self.cors.allowed_origins.is_empty() {
                errors.push(
                    "CORS allowed_origins must not be empty in Production/Staging. \
                     Set explicit origins (e.g. APP_CORS__ALLOWED_ORIGINS__0=https://example.com)."
                        .to_string(),
                );
            } else if self.cors.allowed_origins.contains(&"*".to_string()) {
                errors.push(
                    "CORS wildcard '*' is not allowed in Production/Staging. \
                     Replace with explicit origins (e.g. APP_CORS__ALLOWED_ORIGINS__0=https://example.com)."
                        .to_string(),
                );
            }
        }

        if !errors.is_empty() {
            return Err(ConfigError::ValidationError(errors));
        }

        Ok(())
    }
}

/// Rewrites index-keyed tables produced by the environment provider as arrays.
///
/// `APP_CORS__ALLOWED_ORIGINS__0` reaches the layered config as the path
/// `cors.allowed_origins.0`, which serde reads back as a map instead of the `Vec` the
/// documented indexed-key syntax promises.
fn normalize_indexed_tables(root: &mut Map<String, Value>) {
    let normalized = std::mem::take(root)
        .into_iter()
        .map(|(key, value)| (key, normalize_value(value)))
        .collect();
    *root = normalized;
}

fn normalize_value(value: Value) -> Value {
    let origin = value.origin().map(str::to_string);
    let kind = match value.kind {
        ValueKind::Table(table) => match indexed_table_to_array(&table) {
            Some(array) => ValueKind::Array(array),
            None => ValueKind::Table(
                table
                    .into_iter()
                    .map(|(key, entry)| (key, normalize_value(entry)))
                    .collect(),
            ),
        },
        ValueKind::Array(items) => {
            ValueKind::Array(items.into_iter().map(normalize_value).collect())
        }
        other => other,
    };

    Value::new(origin.as_ref(), kind)
}

fn indexed_table_to_array(table: &Map<String, Value>) -> Option<Vec<Value>> {
    if table.is_empty() {
        return None;
    }

    let mut indexed = table
        .iter()
        .map(|(key, value)| key.parse::<usize>().ok().map(|index| (index, value)))
        .collect::<Option<Vec<_>>>()?;

    indexed.sort_by_key(|(index, _)| *index);
    let contiguous = indexed
        .iter()
        .enumerate()
        .all(|(position, (index, _))| position == *index);

    contiguous.then(|| {
        indexed
            .into_iter()
            .map(|(_, value)| value.clone())
            .collect()
    })
}
