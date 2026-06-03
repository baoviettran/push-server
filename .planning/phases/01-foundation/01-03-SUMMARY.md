---
phase: 01-foundation
plan: 03
subsystem: config-error
tags: [rust, serde, thiserror, clap, toml, env-config]

# Dependency graph
requires:
  - phase: 01-01
    provides: "Cargo.toml with dependencies (thiserror, clap, toml, serde, redis), src/config.rs stub, src/error.rs stub, src/lib.rs module declarations"
  - phase: 01-02
    provides: "src/lib.rs with domain type re-exports"
provides:
  - "AppError enum with 7 variants (Config, NotFound, InvalidTarget, Redis, Serialization, Kafka, Internal) and thiserror derive"
  - "Config, ServerConfig, RedisConfig, KafkaConfig structs with serde defaults and TOML deserialization"
  - "Config::load() with PUSH_SERVER__SECTION__KEY env var override convention"
  - "Required field validation (redis.url, kafka.brokers, kafka.topic) with AppError::Config"
  - "Cli struct via clap derive for --config flag"
  - "main.rs entrypoint that parses CLI args, loads config, initializes tracing"
  - "lib.rs re-exports Config and AppError alongside domain types"
  - "8 unit tests (5 config + 3 error) covering TOML deserialization, defaults, validation, env overrides, Display messages, From conversions"
affects: [02-redis-persistence, 03-connection-manager, 04-router-delivery, 05-input-protocols, 06-scaling]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "12-factor config: TOML base + env var overrides via PUSH_SERVER__SECTION__KEY convention"
    - "serde(default = \"fn_name\") for optional fields with sensible defaults"
    - "thiserror #[from] for auto-conversion from redis::RedisError and serde_json::Error"
    - "Required field validation in Config::validate() with AppError::Config"
    - "std::env::set_var/remove_var require unsafe in Rust 1.95 (edition 2024)"

key-files:
  created: []
  modified: [src/config.rs, src/error.rs, src/main.rs, src/lib.rs]

key-decisions:
  - "env::set_var/remove_var wrapped in unsafe blocks -- Rust 1.95 (edition 2024) marks them as unsafe"
  - "Redis error constructed via std::io::Error conversion for test -- redis 1.x removed ErrorKind::ResponseError variant"
  - "tracing initialized with config.server.log_level string -- simple EnvFilter::new() approach"

patterns-established:
  - "AppError is the single error type for all modules (flat enum with #[from] conversions)"
  - "Config::load() is the single entry point for configuration loading"
  - "Env var override convention: PUSH_SERVER__SECTION__KEY (double underscore nesting)"

requirements-completed: []

# Metrics
duration: 2min
completed: 2026-06-03
---

# Phase 1 Plan 03: Configuration and Error Handling Summary

**TOML config loading with env var overrides, typed AppError with thiserror, clap CLI parsing, and main.rs entrypoint -- cargo check and all 12 tests pass**

## Performance

- **Duration:** 2 min
- **Started:** 2026-06-03T15:24:50Z
- **Completed:** 2026-06-03T15:26:30Z
- **Tasks:** 2
- **Files modified:** 4

## Accomplishments
- AppError enum with 7 variants covering all error domains for Phases 2-6
- Config structs with nested sections (ServerConfig, RedisConfig, KafkaConfig) and serde defaults
- PUSH_SERVER__SECTION__KEY environment variable override convention
- Required field validation with clear error messages indicating which field is missing
- main.rs loads config from TOML file + env overrides via clap CLI args
- lib.rs re-exports Config, AppError, and all domain types
- 8 new unit tests (5 config + 3 error) plus 4 existing type tests = 12 total

## Task Commits

Each task was committed atomically:

1. **Task 1: Implement Config loading with TOML + env overrides and AppError type** - `f315eff` (feat)
2. **Task 2: Wire main.rs entrypoint and add config/error unit tests** - `5cbc497` (feat)

## Files Created/Modified
- `src/config.rs` - Config, ServerConfig, RedisConfig, KafkaConfig structs with serde defaults, Config::load(), env var overrides, Cli struct, 5 unit tests
- `src/error.rs` - AppError enum with 7 variants, #[from] conversions, Display messages, 3 unit tests
- `src/main.rs` - Thin entrypoint: parse CLI args, load config, initialize tracing, log config summary
- `src/lib.rs` - Re-exports Config and AppError alongside domain types

## Decisions Made
- Wrapped `std::env::set_var`/`remove_var` in `unsafe` blocks -- Rust 1.95 (edition 2024) marks these as unsafe; tests are single-threaded so this is safe
- Constructed redis::RedisError in test via `std::io::Error` conversion -- `redis::ErrorKind::ResponseError` was removed in redis 1.x, using `ConnectionRefused` variant as a reliable cross-version alternative
- Initialized tracing with `config.server.log_level` string directly via `EnvFilter::new()` -- simple and avoids complex RUST_LOG parsing

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Missing `use clap::Parser` import in main.rs**
- **Found during:** Task 2 (cargo check after wiring main.rs)
- **Issue:** `Cli::parse()` requires the `Parser` trait to be in scope, but main.rs only imported `Cli` struct
- **Fix:** Added `use clap::Parser;` import to main.rs
- **Files modified:** src/main.rs
- **Verification:** cargo check passes
- **Committed in:** `5cbc497` (Task 2 commit)

**2. [Rule 1 - Bug] redis::ErrorKind::ResponseError removed in redis 1.x**
- **Found during:** Task 2 (cargo test --lib)
- **Issue:** `redis::ErrorKind::ResponseError` variant was removed in redis 1.x breaking change; test compilation failed
- **Fix:** Changed to construct RedisError via `std::io::Error::new(ConnectionRefused, ...)` which reliably converts to redis::RedisError
- **Files modified:** src/error.rs
- **Verification:** cargo test --lib error::tests passes
- **Committed in:** `5cbc497` (Task 2 commit)

**3. [Rule 1 - Bug] env::set_var/remove_var require unsafe in Rust 1.95**
- **Found during:** Task 2 (cargo test --lib)
- **Issue:** Rust 1.95 (edition 2024) marks `std::env::set_var` and `std::env::remove_var` as unsafe, matching the same pattern seen in build.rs (Plan 01)
- **Fix:** Wrapped all env var operations in test_env_override in `unsafe` blocks
- **Files modified:** src/config.rs
- **Verification:** cargo test --lib config::tests passes
- **Committed in:** `5cbc497` (Task 2 commit)

**4. [Rule 1 - Bug] Incorrect tracing initialization in main.rs**
- **Found during:** Task 2 (code review before cargo check)
- **Issue:** Initial tracing init used `cli.config.to_string_lossy()` as fallback EnvFilter, which would have been the config file path string -- not a valid log level filter
- **Fix:** Changed to `tracing_subscriber::fmt().with_env_filter(&config.server.log_level).init()` to use the configured log level directly
- **Files modified:** src/main.rs
- **Verification:** cargo check passes
- **Committed in:** `5cbc497` (Task 2 commit)

---

**Total deviations:** 4 auto-fixed (all bugs, no scope creep)
**Impact on plan:** All auto-fixes necessary for compilation and test correctness. No additional dependencies or scope changes.

## Issues Encountered
- redis 1.x removed several ErrorKind variants -- needed to find an alternative approach for test error construction
- Rust 1.95 requires unsafe for env var mutation -- consistent with build.rs pattern from Plan 01
- clap Parser trait must be explicitly imported even when Cli struct is imported from another module

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- Phase 2 (Redis Persistence) can use Config.redis.url for MultiplexedConnection and AppError::Redis for error propagation
- Phase 3 (Connection Manager) can use Config.server.port and Config.server.keep_alive_interval_secs for SSE setup
- Phase 4 (Router/Delivery) can use AppError::NotFound and AppError::InvalidTarget for routing errors
- Phase 5 (Input Protocols) can use Config.kafka.brokers/topic/group_id for StreamConsumer and AppError::Kafka for error propagation
- Phase 6 (Scaling) can rely on all config being validated at startup

## Self-Check: PASSED

All files found: src/config.rs, src/error.rs, src/main.rs, src/lib.rs, 01-03-SUMMARY.md
All commits found: f315eff, 5cbc497
cargo check: EXIT_CODE=0 (zero errors)
cargo test --lib: EXIT_CODE=0 (12 tests passed)

---
*Phase: 01-foundation*
*Completed: 2026-06-03*
