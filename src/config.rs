use crate::error::AppError;
use clap::Parser;
use serde::Deserialize;
use std::path::Path;

/// CLI arguments for push-server
#[derive(Debug, Parser)]
#[command(name = "push-server", about = "Push notification server")]
pub struct Cli {
    /// Path to TOML configuration file
    #[arg(long, default_value = "config.toml")]
    pub config: std::path::PathBuf,
}

/// Top-level application configuration
#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub server: ServerConfig,
    pub redis: RedisConfig,
    pub kafka: KafkaConfig,
}

/// Server configuration (HTTP/SSE listener settings)
#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    #[serde(default = "default_port")]
    pub port: u16,

    #[serde(default = "default_log_level")]
    pub log_level: String,

    #[serde(default = "default_keep_alive")]
    pub keep_alive_interval_secs: u64,
}

/// Redis connection configuration
#[derive(Debug, Deserialize, Clone)]
pub struct RedisConfig {
    /// Redis connection URL (required)
    pub url: String,
}

/// Kafka consumer configuration
#[derive(Debug, Deserialize, Clone)]
pub struct KafkaConfig {
    /// Kafka broker list, comma-separated (required)
    pub brokers: String,

    /// Kafka topic to consume from (required)
    pub topic: String,

    #[serde(default = "default_group_id")]
    pub group_id: String,

    #[serde(default = "default_auto_offset_reset")]
    pub auto_offset_reset: String,
}

fn default_port() -> u16 {
    3000
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_keep_alive() -> u64 {
    15
}

fn default_group_id() -> String {
    "push-server".to_string()
}

fn default_auto_offset_reset() -> String {
    "latest".to_string()
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: default_port(),
            log_level: default_log_level(),
            keep_alive_interval_secs: default_keep_alive(),
        }
    }
}

impl Config {
    /// Load configuration from a TOML file, then apply environment variable
    /// overrides using the `PUSH_SERVER__SECTION__KEY` convention.
    ///
    /// If `config_path` is provided and the file exists, it is deserialized as
    /// the base config. Otherwise, defaults are used for all optional fields.
    /// Environment variables always take final precedence.
    pub fn load(config_path: Option<&Path>) -> Result<Config, AppError> {
        let mut config = if let Some(path) = config_path {
            if path.exists() {
                let content = std::fs::read_to_string(path).map_err(|e| {
                    AppError::Config(format!("failed to read config file {}: {e}", path.display()))
                })?;
                toml::from_str(&content).map_err(|e| {
                    AppError::Config(format!("failed to parse config file {}: {e}", path.display()))
                })?
            } else {
                // File doesn't exist -- use defaults for optional sections,
                // but required redis/kafka fields will need env var overrides.
                Config {
                    server: ServerConfig::default(),
                    redis: RedisConfig {
                        url: String::new(),
                    },
                    kafka: KafkaConfig {
                        brokers: String::new(),
                        topic: String::new(),
                        group_id: default_group_id(),
                        auto_offset_reset: default_auto_offset_reset(),
                    },
                }
            }
        } else {
            // No config path -- start with defaults
            Config {
                server: ServerConfig::default(),
                redis: RedisConfig {
                    url: String::new(),
                },
                kafka: KafkaConfig {
                    brokers: String::new(),
                    topic: String::new(),
                    group_id: default_group_id(),
                    auto_offset_reset: default_auto_offset_reset(),
                },
            }
        };

        // Apply environment variable overrides
        apply_env_overrides(&mut config);

        // Validate required fields
        config.validate()?;

        Ok(config)
    }

    /// Validate that all required config fields are present and non-empty.
    fn validate(&self) -> Result<(), AppError> {
        if self.redis.url.is_empty() {
            return Err(AppError::Config(
                "required field 'redis.url' is missing — set PUSH_SERVER__REDIS__URL or add to config file".to_string(),
            ));
        }
        if self.kafka.brokers.is_empty() {
            return Err(AppError::Config(
                "required field 'kafka.brokers' is missing — set PUSH_SERVER__KAFKA__BROKERS or add to config file".to_string(),
            ));
        }
        if self.kafka.topic.is_empty() {
            return Err(AppError::Config(
                "required field 'kafka.topic' is missing — set PUSH_SERVER__KAFKA__TOPIC or add to config file".to_string(),
            ));
        }
        Ok(())
    }
}

/// Apply environment variable overrides to the Config using the
/// `PUSH_SERVER__SECTION__KEY` convention (double underscore = nesting).
fn apply_env_overrides(config: &mut Config) {
    // Server overrides
    if let Ok(v) = std::env::var("PUSH_SERVER__SERVER__PORT") {
        if let Ok(port) = v.parse::<u16>() {
            config.server.port = port;
        }
    }
    if let Ok(v) = std::env::var("PUSH_SERVER__SERVER__LOG_LEVEL") {
        config.server.log_level = v;
    }
    if let Ok(v) = std::env::var("PUSH_SERVER__SERVER__KEEP_ALIVE_INTERVAL_SECS") {
        if let Ok(secs) = v.parse::<u64>() {
            config.server.keep_alive_interval_secs = secs;
        }
    }

    // Redis overrides
    if let Ok(v) = std::env::var("PUSH_SERVER__REDIS__URL") {
        config.redis.url = v;
    }

    // Kafka overrides
    if let Ok(v) = std::env::var("PUSH_SERVER__KAFKA__BROKERS") {
        config.kafka.brokers = v;
    }
    if let Ok(v) = std::env::var("PUSH_SERVER__KAFKA__TOPIC") {
        config.kafka.topic = v;
    }
    if let Ok(v) = std::env::var("PUSH_SERVER__KAFKA__GROUP_ID") {
        config.kafka.group_id = v;
    }
    if let Ok(v) = std::env::var("PUSH_SERVER__KAFKA__AUTO_OFFSET_RESET") {
        config.kafka.auto_offset_reset = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_from_toml() {
        let toml_str = r#"
[server]
port = 8080
log_level = "debug"
keep_alive_interval_secs = 30

[redis]
url = "redis://localhost:6379"

[kafka]
brokers = "localhost:9092"
topic = "push-notifications"
group_id = "my-group"
auto_offset_reset = "earliest"
"#;
        let config: Config = toml::from_str(toml_str).expect("failed to parse TOML");
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.server.log_level, "debug");
        assert_eq!(config.server.keep_alive_interval_secs, 30);
        assert_eq!(config.redis.url, "redis://localhost:6379");
        assert_eq!(config.kafka.brokers, "localhost:9092");
        assert_eq!(config.kafka.topic, "push-notifications");
        assert_eq!(config.kafka.group_id, "my-group");
        assert_eq!(config.kafka.auto_offset_reset, "earliest");
    }

    #[test]
    fn test_config_defaults() {
        let toml_str = r#"
[redis]
url = "redis://localhost:6379"

[kafka]
brokers = "localhost:9092"
topic = "push-notifications"
"#;
        let config: Config = toml::from_str(toml_str).expect("failed to parse TOML");
        // Defaults from serde(default = ...)
        assert_eq!(config.server.port, 3000);
        assert_eq!(config.server.log_level, "info");
        assert_eq!(config.server.keep_alive_interval_secs, 15);
        assert_eq!(config.kafka.group_id, "push-server");
        assert_eq!(config.kafka.auto_offset_reset, "latest");
    }

    #[test]
    fn test_config_missing_required() {
        // TOML without redis section -- deserialization should fail
        // because redis.url is required (no default).
        let toml_str = r#"
[kafka]
brokers = "localhost:9092"
topic = "push-notifications"
"#;
        let result: Result<Config, _> = toml::from_str(toml_str);
        assert!(result.is_err());
    }

    #[test]
    fn test_env_override() {
        // Clean up env vars in case of prior test failures
        unsafe {
            std::env::remove_var("PUSH_SERVER__REDIS__URL");
            std::env::remove_var("PUSH_SERVER__KAFKA__BROKERS");
            std::env::remove_var("PUSH_SERVER__KAFKA__TOPIC");
        }

        // Set env vars that provide required fields
        unsafe {
            std::env::set_var("PUSH_SERVER__REDIS__URL", "redis://env:6379");
            std::env::set_var("PUSH_SERVER__KAFKA__BROKERS", "env:9092");
            std::env::set_var("PUSH_SERVER__KAFKA__TOPIC", "env-topic");
            std::env::set_var("PUSH_SERVER__SERVER__PORT", "5000");
        }

        // Load config without a file -- all required fields come from env
        let config = Config::load(None).expect("config should load from env vars");
        assert_eq!(config.redis.url, "redis://env:6379");
        assert_eq!(config.kafka.brokers, "env:9092");
        assert_eq!(config.kafka.topic, "env-topic");
        assert_eq!(config.server.port, 5000);

        // Clean up
        unsafe {
            std::env::remove_var("PUSH_SERVER__REDIS__URL");
            std::env::remove_var("PUSH_SERVER__KAFKA__BROKERS");
            std::env::remove_var("PUSH_SERVER__KAFKA__TOPIC");
            std::env::remove_var("PUSH_SERVER__SERVER__PORT");
        }
    }

    #[test]
    fn test_validate_required_fields() {
        // Create a config with empty required fields and validate
        let config = Config {
            server: ServerConfig::default(),
            redis: RedisConfig {
                url: String::new(),
            },
            kafka: KafkaConfig {
                brokers: String::new(),
                topic: String::new(),
                group_id: default_group_id(),
                auto_offset_reset: default_auto_offset_reset(),
            },
        };
        let result = config.validate();
        assert!(result.is_err());
        let err_msg = format!("{}", result.unwrap_err());
        assert!(err_msg.contains("redis.url"));
    }
}
