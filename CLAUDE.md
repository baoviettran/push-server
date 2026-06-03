<!-- GSD:project-start source:PROJECT.md -->
## Project

**Push Notification Server**

An internal infrastructure service that accepts push notifications from backend services via HTTP, gRPC, or Kafka and delivers them to web browser clients over Server-Sent Events (SSE). It acts as a centralized fan-out layer — producers submit messages through any supported protocol, and the server routes them to the right connected clients based on user, group, or topic subscriptions.

**Core Value:** Reliably deliver every notification to the right client, even when temporarily offline — guaranteed delivery with exactly-once semantics.

### Constraints

- **Language**: Rust — must use async runtime (tokio) for concurrent SSE handling
- **Transport**: SSE only for client delivery — no WebSockets
- **Scale**: Up to 50K concurrent SSE connections, horizontally scalable
- **Storage**: Redis for delivery tracking and message persistence
- **No Auth**: Authentication handled externally, server trusts upstream proxy
<!-- GSD:project-end -->

<!-- GSD:stack-start source:research/STACK.md -->
## Technology Stack

## Recommended Stack
### Core Technologies
| Technology | Version | Purpose | Why Recommended |
|------------|---------|---------|-----------------|
| tokio | 1.52 | Async runtime | De facto standard async runtime for Rust. Required by axum, tonic, rdkafka, and redis-rs. Use `features = ["full"]` for application binary. |
| axum | 0.8 | HTTP server + SSE delivery | Built on hyper/tower by the tokio team. First-class SSE support via `axum::response::sse::{Event, KeepAlive, Sse}`. Shared-state model (`State<Arc<AppState>>`) fits the connection-registry pattern needed for SSE fan-out. Macro-free routing, excellent tower middleware integration. |
| tonic | 0.14 | gRPC server | Standard Rust gRPC framework. Version 0.14 has native axum integration: `Routes::into_axum_router()` converts gRPC routes into an `axum::Router`, enabling HTTP and gRPC to share a single TCP listener. Uses prost for protobuf. |
| rdkafka | 0.39 | Kafka consumer | Wraps librdkafka (C library) for production-grade Kafka support. `StreamConsumer` implements Rust `Stream` trait, integrates naturally with tokio's `select!`. `FutureProducer` for async produce. Only mature Rust Kafka client worth using. |
| redis | 1.2 | Persistence + pub/sub | Just released 1.0 (major milestone). Async support via `tokio-comp` feature. `MultiplexedConnection` is cheap to clone and thread-safe. Supports RESP3 pub/sub on same connection. `connection-manager` feature for automatic reconnection. Used for: delivery tracking, offline message queueing, cross-instance pub/sub coordination. |
| serde + serde_json | 1.0 / 1.0 | Serialization | Non-negotiable for any Rust project handling JSON payloads. serde_json for notification payload serialization/deserialization. |
### Supporting Libraries
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| prost | 0.14 | Protobuf codegen runtime | Runtime dependency for tonic-generated gRPC code. Paired with tonic-build for `.proto` compilation. |
| tonic-build | 0.14 | Protobuf code generation | Build dependency. Compiles `.proto` files into Rust code. Use with `prost` backend (default). |
| tower-http | 0.6 | HTTP middleware | Provides `TraceLayer` (request logging), `CorsLayer` (CORS headers for browser SSE), `TimeoutLayer`, `RequestIdLayer`. Essential for production HTTP services. |
| tower | 0.5 | Service middleware abstractions | Foundation that axum, tonic, and tower-http all build on. Needed directly for `ServiceBuilder` middleware composition. |
| tokio-stream | 0.1 | Stream utilities | `StreamExt` trait for composing async streams. Required for SSE stream handling and Kafka consumer stream processing. |
| futures-util | 0.3 | Stream combinators | `stream::repeat_with`, `StreamExt`, `TryStreamExt` used alongside tokio-stream. Needed for SSE stream construction and Kafka message processing. |
| dashmap | 6.2 | Concurrent hashmap | For the SSE connection registry: maps user/group/topic IDs to their active SSE senders. Lock-free concurrent reads, fine-grained locking for writes. Better than `RwLock<HashMap>` for high-concurrency access patterns. |
| uuid | 1.23 | Unique identifiers | For notification IDs and delivery receipt tracking. Use `v7` feature for time-orderable UUIDs. |
| tracing + tracing-subscriber | 0.1 / 0.3 | Structured logging + tracing | Standard Rust observability stack. `tracing` for instrumented logging, `tracing-subscriber` with `fmt` and `env-filter` features for configuration. Use `#[instrument]` on handlers. |
| thiserror | 2.0 | Error type derivation | For defining application error types with `#[derive(Error)]`. Used for clean error propagation through axum handlers and internal service methods. |
| clap | 4.6 | CLI argument parsing | For server configuration: port, Redis URL, Kafka brokers, log level. Use `derive` feature. |
| tokio-util | 0.7 | Tokio utilities | `CancellationToken` for graceful shutdown coordination across HTTP, gRPC, and Kafka tasks. |
### Development Tools
| Tool | Purpose | Notes |
|------|---------|-------|
| tonic-build (build-dep) | Protobuf codegen | Add to `[build-dependencies]`. Configure in `build.rs` to compile `.proto` files from a `protos/` directory. |
| protobuf compiler (`protoc`) | Required by tonic-build | Must be installed on build machine. Alternatively, use `protoc-src` crate to vendor it. |
## Cargo.toml Skeleton
# Async runtime
# HTTP + SSE
# gRPC
# Kafka
# Redis
# Serialization
# Concurrency
# Observability
# Utilities
## Alternatives Considered
| Recommended | Alternative | When to Use Alternative |
|-------------|-------------|-------------------------|
| axum | actix-web | If the team has deep actix-web expertise. actix-web has its own runtime (not tokio-native), which creates friction with tonic and rdkafka. Avoid for this project. |
| axum | warp | Warp uses filter-based routing which is less ergonomic than axum's handler model. Smaller community. No advantage for SSE. |
| tonic | grpc-rs (grpcio) | grpcio wraps the C++ gRPC core. Heavier build dependency, less idiomatic Rust. tonic is the community standard. |
| rdkafka | kafka-rust (kafka crate) | kafka-rust is unmaintained. rdkafka is the only production-viable Rust Kafka client. No real alternative. |
| rdkafka | krbiker/see-more (pure Rust Kafka) | Experimental pure-Rust Kafka clients are not production-ready. Stick with rdkafka. |
| redis-rs | deadpool-redis | deadpool-redis adds a connection pool on top of redis-rs. Unnecessary because redis-rs `MultiplexedConnection` is already cheap to clone and thread-safe. |
| dashmap | `RwLock<HashMap>` | dashmap provides lock-free reads and fine-grained locking. At 50K concurrent connections, `RwLock` contention becomes a bottleneck. |
| tokio | async-std | axum, tonic, rdkafka, and redis-rs all require tokio. async-std is not compatible with this stack. |
## What NOT to Use
| Avoid | Why | Use Instead |
|-------|-----|-------------|
| actix-web | Separate runtime (actix-rt) incompatible with tonic and rdkafka, which require tokio. Mixing runtimes is a recipe for subtle bugs. | axum (tokio-native) |
| kafka crate (kafka-rust) | Unmaintained since 2019. No async support. Missing critical Kafka features (consumer groups, etc.). | rdkafka |
| sxd-document or quick-xml for notification payloads | The project deals with JSON payloads, not XML. Adding XML parsers is unnecessary scope creep. | serde_json |
| anyhow in library/domain code | anyhow is for applications. For library code and error types that callers need to match on, use thiserror. | thiserror for typed errors, anyhow only in main/binary code |
| `RwLock<HashMap>` for connection registry | Single-writer lock contention at 50K connections. Read-heavy workload (checking which SSE connections to fan out to) gets blocked by any subscription change. | dashmap |
| `async-stream` crate | axum SSE handler can be built with `tokio-stream` and `futures-util` directly. Adding async-stream is an unnecessary dependency. | tokio-stream + futures-util |
| warp | Filter-based routing is harder to maintain for REST APIs. Smaller ecosystem than axum. No meaningful SSE advantage. | axum |
## Stack Patterns by Variant
- Use `tonic::service::Routes::into_axum_router()` to convert gRPC routes into an axum `Router`
- Merge the gRPC router with the HTTP/SSE router via `Router::merge()`
- Both share the same hyper backend and tokio runtime
- Single TCP listener, simpler deployment
- Spawn two separate `tokio::spawn` tasks, one for axum HTTP and one for tonic gRPC
- More operational flexibility (independent scaling, different middleware)
- Use when the gRPC service has different security or timeout requirements
- Each server instance subscribes to Redis pub/sub channels for topic/group routing
- When server A receives a notification for a user connected to server B, server A publishes to Redis, server B picks it up and delivers via SSE
- Kafka consumer group handles partitioned consumption (one partition consumed by one instance)
## Version Compatibility
| Package A | Compatible With | Notes |
|-----------|-----------------|-------|
| axum 0.8 | tonic 0.14 | tonic 0.14 has native `AxumRouter` and `Routes::into_axum_router()` integration. This is the first tonic version with built-in axum coexistence. |
| axum 0.8 | tower 0.5, tower-http 0.6 | axum 0.8 depends on tower 0.5 and tower-http 0.6. Do not mix with older tower 0.4. |
| rdkafka 0.39 | tokio 1.x | rdkafka uses `tokio` feature for async. Requires librdkafka C library; `cmake-build` feature compiles from source. |
| redis 1.2 | tokio 1.x | Use `tokio-comp` feature. `connection-manager` for auto-reconnect. Version 1.0+ has breaking changes from 0.x -- see "Upgrading to version 1" in docs. |
| tonic 0.14 | prost 0.14 | Must match tonic and prost versions. tonic-build 0.14 generates code targeting prost 0.14. |
## Key Architectural Notes
### SSE in axum
- axum's `Sse<impl Stream<Item = Result<Event, E>>>` is the response type for SSE endpoints
- `KeepAlive::default()` sends periodic keep-alive comments to prevent proxy/LoadBalancer connection drops
- Each SSE connection is represented as a `Stream` that produces `Event` items
- Use `tokio::sync::broadcast` or `tokio::sync::mpsc` channels to feed events into SSE streams from the notification dispatcher
### Connection Registry Pattern
- `DashMap<String, Sender<Notification>>` maps user IDs to their SSE channel senders
- On SSE connect: insert sender into registry
- On SSE disconnect: remove from registry (use `tokio_stream` `StreamExt::on_disconnect` or `AbortHandle`)
- For group/topic targeting: additional `DashMap` maps group/topic IDs to sets of user IDs
### Redis Usage Strategy
- **Delivery tracking:** Redis Hash per notification storing status (pending/delivered/acknowledged)
- **Offline queue:** Redis List per user for messages queued while disconnected
- **Cross-instance fan-out:** Redis pub/sub channels for topic/group message distribution across server instances
- **RESP3 pub/sub (recommended):** Subscribe on the same multiplexed connection using `set_push_sender()`, avoiding a dedicated pub/sub connection
### Kafka Consumer Pattern
- `StreamConsumer` with a consumer group ID for partitioned consumption
- Each server instance is a consumer in the group; Kafka handles partition assignment
- Manual offset commit (`enable.auto.commit = false`) for exactly-once delivery guarantees
- Process notification, persist to Redis if target user offline, then commit offset
## Sources
- Context7 `/websites/rs_tokio` -- tokio setup, features, runtime configuration (HIGH confidence)
- Context7 `/websites/rs_axum_axum` -- axum SSE, state management, routing, middleware (HIGH confidence)
- Context7 `/websites/rs_tonic_0_14_6_tonic` -- tonic gRPC setup, axum integration, AxumRouter, Routes (HIGH confidence)
- Context7 `/fede1024/rust-rdkafka` -- rdkafka StreamConsumer, FutureProducer async patterns (HIGH confidence)
- Context7 `/websites/rs_redis_0_32_7_redis` -- redis-rs async pub/sub, RESP3, connection management (HIGH confidence, verified against 1.2 docs)
- docs.rs/redis/1.2.2 -- redis-rs 1.x features, upgrade notes, async API, connection-manager (HIGH confidence)
- crates.io API -- verified current versions for all crates as of 2026-06-03 (HIGH confidence)
<!-- GSD:stack-end -->

<!-- GSD:conventions-start source:CONVENTIONS.md -->
## Conventions

Conventions not yet established. Will populate as patterns emerge during development.
<!-- GSD:conventions-end -->

<!-- GSD:architecture-start source:ARCHITECTURE.md -->
## Architecture

Architecture not yet mapped. Follow existing patterns found in the codebase.
<!-- GSD:architecture-end -->

<!-- GSD:skills-start source:skills/ -->
## Project Skills

No project skills found. Add skills to any of: `.claude/skills/`, `.agents/skills/`, `.cursor/skills/`, `.github/skills/`, or `.codex/skills/` with a `SKILL.md` index file.
<!-- GSD:skills-end -->

<!-- GSD:workflow-start source:GSD defaults -->
## GSD Workflow Enforcement

Before using Edit, Write, or other file-changing tools, start work through a GSD command so planning artifacts and execution context stay in sync.

Use these entry points:
- `/gsd-quick` for small fixes, doc updates, and ad-hoc tasks
- `/gsd-debug` for investigation and bug fixing
- `/gsd-execute-phase` for planned phase work

Do not make direct repo edits outside a GSD workflow unless the user explicitly asks to bypass it.
<!-- GSD:workflow-end -->



<!-- GSD:profile-start -->
## Developer Profile

> Profile not yet configured. Run `/gsd-profile-user` to generate your developer profile.
> This section is managed by `generate-claude-profile` -- do not edit manually.
<!-- GSD:profile-end -->
