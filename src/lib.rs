pub mod config;
pub mod error;
pub mod proto;
pub mod types;

// Re-exports for convenience -- all downstream modules import from here
pub use types::{DeliveryStatus, Notification, RoutingTarget, SseEvent};

// Future re-exports (Plan 03):
// pub use config::Config;
// pub use error::AppError;
