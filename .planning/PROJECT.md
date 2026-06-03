# Push Notification Server

## What This Is

An internal infrastructure service that accepts push notifications from backend services via HTTP, gRPC, or Kafka and delivers them to web browser clients over Server-Sent Events (SSE). It acts as a centralized fan-out layer — producers submit messages through any supported protocol, and the server routes them to the right connected clients based on user, group, or topic subscriptions.

## Core Value

Reliably deliver every notification to the right client, even when temporarily offline — guaranteed delivery with exactly-once semantics.

## Requirements

### Validated

<!-- Shipped and confirmed valuable. -->

(None yet — ship to validate)

### Active

<!-- Current scope. Building toward these. -->

- [ ] Accept notification submissions via HTTP REST API
- [ ] Accept notification submissions via gRPC
- [ ] Accept notification submissions via Kafka consumer
- [ ] Deliver notifications to web clients via SSE
- [ ] Target notifications to specific users by user ID
- [ ] Target notifications to groups of users
- [ ] Target notifications to topic channels (pub/sub)
- [ ] Guarantee delivery — persist undelivered messages in Redis
- [ ] Redeliver missed notifications when client reconnects
- [ ] Track delivery status (pending, delivered, acknowledged)
- [ ] Handle up to 50K concurrent SSE connections
- [ ] Support horizontal scaling (multiple server instances)

### Out of Scope

<!-- Explicit boundaries. Includes reasoning to prevent re-adding. -->

- Authentication/authorization — handled by external gateway/proxy
- Mobile push (APNs/FCM) — web-only SSE delivery for now
- WebSocket transport — explicitly excluded, SSE-only
- Notification templating/formatting — server delivers raw payloads
- Admin UI/dashboard — infrastructure service, no management interface needed
- Rate limiting — delegated to upstream gateway

## Context

- Internal platform service — multiple backend systems will push notifications through this server
- Web browser clients connect via SSE and receive targeted notifications
- Rust chosen for high-concurrency I/O performance and memory safety
- Redis provides fast persistence for delivery tracking and offline message queueing
- Kafka is both an input channel and potential internal backbone for distributing messages across server instances
- No auth layer needed — an external gateway/proxy handles authentication before traffic reaches this service
- gRPC provides type-safe, efficient communication for internal services
- HTTP REST provides flexibility for ad-hoc integrations

## Constraints

- **Language**: Rust — must use async runtime (tokio) for concurrent SSE handling
- **Transport**: SSE only for client delivery — no WebSockets
- **Scale**: Up to 50K concurrent SSE connections, horizontally scalable
- **Storage**: Redis for delivery tracking and message persistence
- **No Auth**: Authentication handled externally, server trusts upstream proxy

## Key Decisions

<!-- Decisions that constrain future work. Add throughout project lifecycle. -->

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| SSE over WebSockets | One-way push fits notification use case, simpler protocol, auto-reconnect built into browser | — Pending |
| Redis for persistence | Fast in-memory store, pub/sub for cross-instance coordination, sufficient for medium scale | — Pending |
| Three input protocols (HTTP/gRPC/Kafka) | Flexibility for different producer types — HTTP for ad-hoc, gRPC for internal services, Kafka for event streams | — Pending |
| No auth layer | External gateway handles auth — keeps server focused and simple | — Pending |
| Rust + tokio async runtime | Best fit for high-concurrency I/O, memory-safe, zero-cost abstractions | — Pending |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd:complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-06-03 after initialization*
