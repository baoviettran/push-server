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
#[serde(tag = "type", content = "id", rename_all = "lowercase")]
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
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SseEvent {
    /// SSE event ID used for Last-Event-ID reconnect replay.
    pub id: String,
    /// Event type name ("notification", "heartbeat", etc.).
    pub event: String,
    /// JSON-serialized payload (the Notification as a JSON string).
    pub data: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_notification_serialization_roundtrip() {
        let notification = Notification {
            id: Uuid::now_v7(),
            target: RoutingTarget::User("alice".into()),
            payload: "hello".into(),
            title: Some("title".into()),
            created_at: Utc::now(),
        };

        let json = serde_json::to_string(&notification).expect("serialize");
        let deserialized: Notification =
            serde_json::from_str(&json).expect("deserialize");

        assert_eq!(notification, deserialized);
    }

    #[test]
    fn test_routing_target_serde_tag() {
        let target = RoutingTarget::User("alice".into());
        let json = serde_json::to_string(&target).expect("serialize");
        assert!(json.contains("\"type\":\"user\""));
        assert!(json.contains("\"id\":\"alice\""));

        // Deserialize from JSON with group variant
        let deserialized: RoutingTarget =
            serde_json::from_str(r#"{"type":"group","id":"engineering"}"#).expect("deserialize");
        assert_eq!(
            deserialized,
            RoutingTarget::Group("engineering".into())
        );
    }

    #[test]
    fn test_delivery_status_variants() {
        // Serialize each variant and verify JSON representation
        let pending_json = serde_json::to_string(&DeliveryStatus::Pending).unwrap();
        let delivered_json = serde_json::to_string(&DeliveryStatus::Delivered).unwrap();
        let acknowledged_json = serde_json::to_string(&DeliveryStatus::Acknowledged).unwrap();

        assert_eq!(pending_json, "\"Pending\"");
        assert_eq!(delivered_json, "\"Delivered\"");
        assert_eq!(acknowledged_json, "\"Acknowledged\"");

        // Deserialize each back
        let pending: DeliveryStatus = serde_json::from_str(&pending_json).unwrap();
        let delivered: DeliveryStatus = serde_json::from_str(&delivered_json).unwrap();
        let acknowledged: DeliveryStatus = serde_json::from_str(&acknowledged_json).unwrap();

        assert_eq!(pending, DeliveryStatus::Pending);
        assert_eq!(delivered, DeliveryStatus::Delivered);
        assert_eq!(acknowledged, DeliveryStatus::Acknowledged);
    }

    #[test]
    fn test_sse_event_serialization() {
        let sse_event = SseEvent {
            id: "evt-001".into(),
            event: "notification".into(),
            data: "{\"id\":\"test\"}".into(),
        };

        let json = serde_json::to_string(&sse_event).expect("serialize");
        let deserialized: SseEvent =
            serde_json::from_str(&json).expect("deserialize");

        assert_eq!(sse_event, deserialized);
    }
}
