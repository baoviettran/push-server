use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A push notification to be delivered to a target client.
///
/// Server-generated UUID v7 ID (D-11, D-12). Single JSON representation
/// for both SSE delivery and Redis persistence (D-10).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Notification {
    /// Server-generated UUID v7, always present after creation (D-11, D-12).
    /// Producers don't provide this field; the server assigns it.
    pub id: Uuid,

    /// Routing target (user, group, or topic).
    pub target: RoutingTarget,

    /// Raw payload -- server doesn't interpret content.
    pub payload: String,

    /// Optional display title for the notification.
    pub title: Option<String>,

    /// Creation timestamp, time-orderable for event replay ordering.
    pub created_at: DateTime<Utc>,
}

/// Routing target for a notification.
///
/// Uses serde tagged enum representation so the same JSON shape works
/// for SSE delivery to browsers and Redis persistence (D-10).
/// Produces JSON like: {"type":"user","id":"alice"}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", content = "id")]
pub enum RoutingTarget {
    /// Deliver to a specific user by user ID.
    User(String),
    /// Deliver to all members of a named group.
    Group(String),
    /// Deliver to all subscribers of a topic channel (pub/sub).
    Topic(String),
}

/// Delivery status of a notification.
///
/// Tracked in Redis Hash per notification for delivery guarantees.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DeliveryStatus {
    /// Notification accepted but not yet delivered to the target.
    Pending,
    /// Notification delivered to at least one SSE connection for the target.
    Delivered,
    /// Client acknowledged receipt via Last-Event-ID replay confirmation.
    Acknowledged,
}

/// SSE event wrapper for client delivery.
///
/// This struct represents the shape of events sent over SSE.
/// The `data` field contains a JSON-serialized Notification payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SseEvent {
    /// SSE event ID used for Last-Event-ID reconnect replay.
    pub id: String,
    /// Event type name ("notification", "heartbeat", etc.).
    pub event: String,
    /// JSON-serialized payload (the Notification as a JSON string).
    pub data: String,
}
