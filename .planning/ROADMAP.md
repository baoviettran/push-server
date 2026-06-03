# Roadmap: Push Notification Server

## Overview

Build a Rust-based SSE push notification server as a series of horizontal technical layers, assembled from the inside out. We start with domain types and configuration (zero dependencies), then build the Redis persistence layer (so state can survive restarts), then the connection manager and SSE delivery mechanism (the core product), then the routing logic that resolves targets and tracks delivery, then the three input protocols that let producers submit notifications, and finally the operational layer for horizontal scaling, graceful shutdown, and backpressure. Each phase produces a complete, independently testable technical layer.

## Phases

**Phase Numbering:**

- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [x] **Phase 1: Foundation** - Domain types, configuration, error types, Cargo.toml dependency skeleton
- [ ] **Phase 2: Redis Persistence** - Event persistence, offline queueing, Redis Streams and pub/sub helpers
- [ ] **Phase 3: Connection Manager + SSE Delivery** - SSE connection lifecycle, keep-alive, reconnect replay, clean teardown
- [ ] **Phase 4: Router + Delivery Tracking** - Target resolution (user/group/topic), fan-out, delivery status tracking
- [ ] **Phase 5: Input Protocols** - HTTP REST, gRPC, and Kafka notification ingestion endpoints
- [ ] **Phase 6: Scaling & Operations** - Cross-instance coordination, graceful shutdown, backpressure

## Phase Details

### Phase 1: Foundation

**Goal**: All shared domain types, configuration loading, and error handling are defined so every subsequent phase has a common vocabulary and no ambiguity about data shapes.
**Depends on**: Nothing (first phase)
**Requirements**: (scaffolding phase -- no v1 requirements mapped here)
**Success Criteria** (what must be TRUE):

  1. All core types compile: `Notification`, `RoutingTarget`, `DeliveryStatus`, `SseEvent`, `AppError`, and `Config`
  2. `Config` can be loaded from environment variables or a TOML file with sensible defaults
  3. `cargo check` passes with the full dependency skeleton in Cargo.toml (tokio, axum, tonic, rdkafka, redis, dashmap, serde, prost-build)
  4. `build.rs` generates protobuf Rust code from `.proto` definitions without errors

**Plans**: 3 plans

Plans:
**Wave 1**

- [x] 01-01-PLAN.md — Cargo.toml dependency skeleton, build.rs protobuf codegen, src/ module structure

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 01-02-PLAN.md — Domain types (Notification, RoutingTarget, DeliveryStatus, SseEvent) with serde and unit tests
- [x] 01-03-PLAN.md — Config loading (TOML + env overrides via PUSH_SERVER__ convention), AppError type, main.rs entrypoint

### Phase 2: Redis Persistence

**Goal**: All notification state can be persisted to and retrieved from Redis, supporting event replay and offline message queueing, so no data is lost when clients disconnect.
**Depends on**: Phase 1
**Requirements**: DLV-01, DLV-03
**Success Criteria** (what must be TRUE):

  1. A notification event can be stored in a Redis Stream and retrieved by event ID for Last-Event-ID replay
  2. Messages for offline users are queued in a per-user Redis structure and can be drained in order when the user reconnects
  3. Redis pub/sub helper can publish a signal message and a subscriber receives it
  4. All Redis operations use a connection pool with automatic reconnection

**Plans**: TBD

Plans:

- [ ] 02-01: Redis connection pool and key conventions module
- [ ] 02-02: Redis Streams helper for event persistence and retrieval by ID range
- [ ] 02-03: Offline message queue operations (enqueue, drain, prune)
- [ ] 02-04: Redis pub/sub helper for cross-instance signaling

### Phase 3: Connection Manager + SSE Delivery

**Goal**: Web clients can connect via SSE, receive real-time notifications with keep-alive heartbeats, reconnect with automatic event replay using Last-Event-ID, and have their connections cleanly torn down when they disconnect.
**Depends on**: Phase 1, Phase 2
**Requirements**: SSE-01, SSE-02, SSE-03
**Success Criteria** (what must be TRUE):

  1. A client can open an SSE connection to `/events?user_id=X` and receive keep-alive heartbeat events every 15 seconds
  2. A client that disconnects and reconnects with a `Last-Event-ID` header receives all events that occurred after that ID, with no duplicates
  3. When a client disconnects (gracefully or by timeout), the connection is removed from the registry within seconds and no zombie entries remain in the DashMap
  4. A notification sent to a connected user's broadcast channel arrives as a correctly formatted SSE `data:` event with an `id:` field

**Plans**: TBD

Plans:

- [ ] 03-01: Connection registry (DashMap + per-user broadcast channels + RAII guards)
- [ ] 03-02: SSE handler with keep-alive heartbeats and event formatting
- [ ] 03-03: Last-Event-ID reconnect replay using Redis Streams backfill
- [ ] 03-04: Zombie connection detection and cleanup sweep

### Phase 4: Router + Delivery Tracking

**Goal**: Producers can target notifications to specific users, topic channels, or named groups, and the system correctly routes each notification only to the intended recipients while tracking delivery status.
**Depends on**: Phase 1, Phase 2, Phase 3
**Requirements**: RTE-01, RTE-02, RTE-03, DLV-02
**Success Criteria** (what must be TRUE):

  1. A notification targeted at user ID "alice" is delivered only to alice's active SSE connections, not to any other user
  2. A notification published to topic "orders" is delivered only to clients subscribed to the "orders" topic
  3. A notification sent to group "engineering" is delivered to all members of that group
  4. The delivery status of a notification can be queried and returns one of: pending, delivered, or acknowledged
  5. Routed notifications are fanned out both to local broadcast channels and to Redis pub/sub for cross-instance delivery

**Plans**: TBD

Plans:

- [ ] 04-01: Router module with target resolution (user, topic, group)
- [ ] 04-02: Fan-out logic (local broadcast + Redis pub/sub signal)
- [ ] 04-03: Delivery status tracking in Redis Hashes with query endpoint
- [ ] 04-04: Topic subscription management (subscribe/unsubscribe per user)

### Phase 5: Input Protocols

**Goal**: Producers can submit notifications through any of the three supported input channels (HTTP REST, gRPC, or Kafka) and have them routed and delivered to the right clients.
**Depends on**: Phase 1, Phase 4
**Requirements**: INP-01, INP-02, INP-03
**Success Criteria** (what must be TRUE):

  1. A producer can POST a JSON notification to `/api/v1/notify` and receive a 202 Accepted with a notification ID, and the notification is delivered to the target client
  2. A producer can call the gRPC `NotifyService.Submit` method with a typed protobuf message and receive a notification ID, and the notification is delivered to the target client
  3. A producer can publish a notification event to a Kafka topic and the server consumes it and delivers the notification to the target client
  4. All three input channels normalize notifications into the same canonical format and route through the same router

**Plans**: TBD

Plans:

- [ ] 05-01: HTTP REST ingestion endpoint (POST /api/v1/notify)
- [ ] 05-02: gRPC service implementation with protobuf definitions and single-port deployment
- [ ] 05-03: Kafka consumer with manual offset management and rebalance handling

### Phase 6: Scaling & Operations

**Goal**: Multiple server instances can run behind a load balancer, coordinate via Redis pub/sub, drain connections gracefully on shutdown, and protect against slow clients consuming unbounded memory.
**Depends on**: Phase 1, Phase 2, Phase 3, Phase 4, Phase 5
**Requirements**: OPS-01, OPS-02, OPS-03
**Success Criteria** (what must be TRUE):

  1. A notification submitted on instance A is delivered to a client connected to instance B via Redis pub/sub coordination
  2. Sending SIGTERM to a running server instance causes it to drain all SSE connections, persist in-flight state to Redis, and commit Kafka offsets before exiting -- with zero message loss
  3. A slow client that cannot consume events fast enough triggers backpressure handling (event dropping or queue bounding) rather than causing unbounded memory growth

**Plans**: TBD

Plans:

- [ ] 06-01: Cross-instance coordination via Redis pub/sub (publish + subscribe loops)
- [ ] 06-02: Graceful shutdown with CancellationToken, connection drain, and Kafka offset commit
- [ ] 06-03: Backpressure detection and handling (slow client detection, broadcast lag recovery)

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 3 → 4 → 5 → 6

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Foundation | 3/3 | Complete | 2026-06-03 |
| 2. Redis Persistence | 0/4 | Not started | - |
| 3. Connection Manager + SSE Delivery | 0/4 | Not started | - |
| 4. Router + Delivery Tracking | 0/4 | Not started | - |
| 5. Input Protocols | 0/3 | Not started | - |
| 6. Scaling & Operations | 0/3 | Not started | - |
