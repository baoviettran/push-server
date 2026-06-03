use thiserror::Error;

/// Unified application error type for clean propagation through async boundaries
/// and axum handlers. Covers all error domains needed by Phases 2-6.
#[derive(Error, Debug)]
pub enum AppError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("notification not found: {id}")]
    NotFound { id: String },

    #[error("invalid routing target: {0}")]
    InvalidTarget(String),

    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("JSON serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Kafka error: {0}")]
    Kafka(String),

    #[error("internal error: {0}")]
    Internal(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_error_display() {
        let err = AppError::Config("missing redis url".to_string());
        assert_eq!(format!("{err}"), "configuration error: missing redis url");

        let err = AppError::NotFound {
            id: "abc-123".to_string(),
        };
        assert!(format!("{err}").contains("abc-123"));

        let err = AppError::InvalidTarget("bad target".to_string());
        assert!(format!("{err}").contains("bad target"));

        let err = AppError::Kafka("broker down".to_string());
        assert!(format!("{err}").contains("broker down"));

        let err = AppError::Internal("something broke".to_string());
        assert!(format!("{err}").contains("something broke"));
    }

    #[test]
    fn test_app_error_from_serde_json() {
        let result: Result<i32, AppError> =
            serde_json::from_str::<i32>("not a number").map_err(Into::into);
        assert!(result.is_err());
        let err = result.unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("JSON serialization error") || msg.contains("serde_json"));
    }

    #[test]
    fn test_app_error_from_redis() {
        // Verify the From<redis::RedisError> impl compiles and the variant
        // exists with correct Display message. We construct a RedisError via
        // a string conversion since ErrorKind variants differ across versions.
        let err = AppError::Redis(redis::RedisError::from(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            "connection refused",
        )));
        let msg = format!("{err}");
        assert!(msg.contains("Redis error"));
    }
}
