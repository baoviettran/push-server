---
phase: 01-foundation
plan: 02
subsystem: domain-types
tags: [rust, serde, uuid, chrono, domain-types]

# Dependency graph
requires:
  - phase: 01-01
    provides: "Cargo.toml with dependencies (uuid, chrono, serde), src/types.rs stub, src/lib.rs module declarations"
provides:
  - "Notification struct with id (Uuid v7), target (RoutingTarget), payload (String), title (Option<String>), created_at (DateTime<Utc>)"
  - "RoutingTarget enum with User/Group/Topic variants, serde tagged (type/id), lowercase rename"
  - "DeliveryStatus enum with Pending/Delivered/Acknowledged variants"
  - "SseEvent struct with id, event, data fields"
  - "lib.rs re-exports all 4 domain types"
  - "4 unit tests covering JSON round-trip, tagged serde, variant serialization"
affects: [01-03-config-error, 02-redis-persistence, 03-connection-manager, 04-router-delivery, 05-input-protocols]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "serde tagged enum: RoutingTarget uses #[serde(tag = \"type\", content = \"id\", rename_all = \"lowercase\")]"
    - "Notification.id is Uuid v7, server-generated, always present (D-11, D-12)"
    - "Single JSON representation for Notification across SSE and Redis (D-10)"
    - "All domain types derive Debug, Clone, Serialize, Deserialize, PartialEq"

key-files:
  created: []
  modified: [src/types.rs, src/lib.rs]

key-decisions:
  - "Added serde(rename_all = \"lowercase\") to RoutingTarget so variant names serialize as lowercase (\"user\" not \"User\") in JSON"
  - "Added PartialEq to SseEvent derive list (required for unit test equality assertions)"

patterns-established:
  - "Domain types use native Rust structs with serde, no prost dependency (D-03)"
  - "Uuid v7 for time-orderable notification IDs (D-11)"
  - "Tagged enum pattern for RoutingTarget produces single JSON representation (D-10)"

requirements-completed: []

# Metrics
duration: 2min
completed: 2026-06-03
---

# Phase 1 Plan 02: Domain Types Summary

**Notification, RoutingTarget, DeliveryStatus, and SseEvent domain types with serde serialization, tagged enum for routing targets, UUID v7 IDs, and 4 passing unit tests**

## Performance

- **Duration:** 2 min
- **Started:** 2026-06-03T15:20:04Z
- **Completed:** 2026-06-03T15:22:00Z
- **Tasks:** 2
- **Files modified:** 2

## Accomplishments
- All four domain types implemented with correct derive macros and serde attributes
- RoutingTarget uses tagged enum serialization (`{"type":"user","id":"alice"}`) with lowercase variant names
- lib.rs re-exports all domain types for downstream module consumption
- 4 unit tests verify JSON round-trip, tagged serde format, variant serialization, and SSE event equality

## Task Commits

Each task was committed atomically:

1. **Task 1: Implement domain types in src/types.rs** - `cb9f666` (feat)
2. **Task 2: Wire re-exports in lib.rs and add type unit tests** - `d3d07ae` (feat)

## Files Created/Modified
- `src/types.rs` - Notification, RoutingTarget, DeliveryStatus, SseEvent structs/enums with serde derives and 4 unit tests
- `src/lib.rs` - Re-exports of all 4 domain types; commented-out future re-exports for Plan 03

## Decisions Made
- Added `#[serde(rename_all = "lowercase")]` to `RoutingTarget` enum so JSON variant names are lowercase (`"user"` not `"User"`) -- matches the plan's expected format and is the conventional lowercase HTTP/JSON style
- Added `PartialEq` to `SseEvent` derive list -- required for `assert_eq!` in unit tests and useful for downstream equality comparisons

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing Critical] Added PartialEq to SseEvent derive list**
- **Found during:** Task 2 (unit test compilation)
- **Issue:** Plan specified SseEvent derives as `Debug, Clone, Serialize, Deserialize` (no PartialEq), but the plan's own unit test uses `assert_eq!` which requires PartialEq
- **Fix:** Added `PartialEq` to SseEvent's derive macro list
- **Files modified:** src/types.rs
- **Verification:** cargo test --lib types::tests passes
- **Committed in:** `d3d07ae` (Task 2 commit)

**2. [Rule 1 - Bug] Added serde(rename_all = "lowercase") to RoutingTarget**
- **Found during:** Task 2 (routing target serde tag test)
- **Issue:** serde serializes enum variant names as-is (`"User"`), but plan expects lowercase (`"user"`) in JSON output. Test assertion `json.contains("\"type\":\"user\"")` failed because actual output was `{"type":"User","id":"alice"}`
- **Fix:** Added `rename_all = "lowercase"` to `#[serde(tag = "type", content = "id")]` attribute
- **Files modified:** src/types.rs
- **Verification:** cargo test --lib types::tests passes, JSON output is `{"type":"user","id":"alice"}`
- **Committed in:** `d3d07ae` (Task 2 commit)

**3. [Rule 1 - Bug] Fixed test assertion for serde_json whitespace handling**
- **Found during:** Task 2 (routing target serde tag test)
- **Issue:** First test fix attempt used `"type": "user"` (with space) but `serde_json::to_string` outputs compact JSON without spaces (`"type":"user"`)
- **Fix:** Corrected assertion to match compact JSON format. After adding `rename_all = "lowercase"`, the compact format matched correctly
- **Files modified:** src/types.rs
- **Verification:** cargo test --lib types::tests passes
- **Committed in:** `d3d07ae` (Task 2 commit)

---

**Total deviations:** 3 auto-fixed (2 bugs, 1 missing critical)
**Impact on plan:** All auto-fixes necessary for test correctness and consistent JSON wire format. No scope creep.

## Issues Encountered
- serde serializes enum variant names as PascalCase by default -- `rename_all = "lowercase"` attribute needed for lowercase JSON output
- SseEvent missing PartialEq derive caused test compilation failure -- added to match plan's test requirements

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- Plan 03 (Config + Error) can proceed -- all domain types are defined and re-exported
- Phase 2 (Redis Persistence) can reference Notification and DeliveryStatus types for Redis Hash/Stream operations
- Phase 3 (Connection Manager) can use `Sender<Notification>` in the DashMap connection registry
- Phase 5 (Input Protocols) can construct Notification structs with server-generated UUID v7 IDs

## Self-Check: PASSED

All files found: src/types.rs, src/lib.rs, 01-02-SUMMARY.md
All commits found: cb9f666, d3d07ae
cargo check: EXIT_CODE=0 (zero errors)
cargo test --lib types::tests: EXIT_CODE=0 (4 tests passed)

---
*Phase: 01-foundation*
*Completed: 2026-06-03*
