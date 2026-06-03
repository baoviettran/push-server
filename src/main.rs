use clap::Parser;
use push_server::{config::Cli, AppError, Config};
use tracing::info;

fn main() -> Result<(), AppError> {
    // Parse CLI arguments
    let cli = Cli::parse();

    // Load configuration (TOML file + env var overrides)
    let config = Config::load(Some(&cli.config))?;

    // Initialize tracing with configured log level
    tracing_subscriber::fmt()
        .with_env_filter(&config.server.log_level)
        .init();

    info!(
        port = config.server.port,
        log_level = %config.server.log_level,
        keep_alive_secs = config.server.keep_alive_interval_secs,
        "Server configuration loaded"
    );
    info!(redis_url = %config.redis.url, "Redis configured");
    info!(
        brokers = %config.kafka.brokers,
        topic = %config.kafka.topic,
        group_id = %config.kafka.group_id,
        "Kafka configured"
    );

    // TODO: push_server::run(config) will be added in Phase 3 when SSE handler exists
    Ok(())
}
