pub mod config;
pub mod error;
pub mod proto;
pub mod types;

// Re-exports for convenience -- all downstream modules import from here
pub use config::Config;
pub use error::AppError;
pub use types::{DeliveryStatus, Notification, RoutingTarget, SseEvent};
