# Tasks: BP Notes Diagnostic Logging Signals (Telemetry v1)

**Input**: Design documents from `/specs/023-telemetry-v1-signals/`
**Prerequisites**: `plan.md` (required), `spec.md` (required for user stories), `research.md`, `data-model.md`, `contracts/`

**Tests**: Tests are required for this feature (`FR-017`, `FR-018`).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`)
- Every task includes a concrete file path

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare test and contract scaffolding for Telemetry v1 delivery.

- [x] T001 Create backend telemetry test module scaffold in src-tauri/tests/telemetry/mod.rs
- [x] T002 [P] Create frontend telemetry test suite scaffold in src/test/telemetry/logsTelemetry.test.tsx
- [x] T003 [P] Add Telemetry v1 contract baseline examples in specs/023-telemetry-v1-signals/contracts/telemetry.openapi.yaml

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Build shared telemetry primitives required by all user stories.

**⚠️ CRITICAL**: No user story work begins until this phase is complete.

- [x] T004 Implement closed Telemetry v1 enums and canonical event struct in src-tauri/src/managers/debug_logs.rs
- [x] T005 Implement context allowlist and truncation sanitizer utilities in src-tauri/src/managers/debug_logs.rs
- [x] T006 Implement bounded persisted telemetry store with oldest-first eviction in src-tauri/src/managers/debug_logs.rs
- [x] T007 Implement telemetry query/clear/export command interfaces in src-tauri/src/commands/debug_logs.rs
- [x] T008 Register telemetry manager exports in src-tauri/src/managers/mod.rs
- [x] T009 Register telemetry command exports and invoke handlers in src-tauri/src/commands/mod.rs
- [x] T010 Wire telemetry manager state initialization in src-tauri/src/lib.rs
- [x] T011 Extend frontend telemetry store types for stage/outcome filters and grouped sessions in src/stores/debugLogStore.ts
- [x] T012 Extend telemetry hook API bridge for query/clear/export operations in src/hooks/useDebugLogs.ts
- [x] T013 Regenerate and align command/type bindings in src/bindings.ts

**Checkpoint**: Foundation complete; user stories can be implemented independently.

---

## Phase 3: User Story 1 - Correlated session diagnostics in app (Priority: P1) 🎯 MVP

**Goal**: Deliver session-grouped, filterable in-app diagnostics with deterministic session export.

**Independent Test**: Start one hotkey recording session; verify grouped timeline, level/stage/outcome filters, and selected-session JSON export from the logs view.

### Tests for User Story 1

- [x] T014 [P] [US1] Add frontend test for logs filters and grouped timeline interactions in src/test/telemetry/logs-grouping-filters.test.tsx
- [x] T015 [P] [US1] Add backend smoke-path test for expected session event chain ordering in src-tauri/tests/telemetry/session_timeline_smoke.rs

### Implementation for User Story 1

- [x] T016 [US1] Implement level/stage/outcome filter controls in src/components/settings/debug/LogsView.tsx
- [x] T017 [US1] Implement session group collapse/expand state behavior in src/stores/debugLogStore.ts
- [x] T018 [US1] Render grouped session timeline with deterministic ordering in src/components/settings/debug/LogsView.tsx
- [x] T019 [US1] Implement selected-session pretty JSON export action wiring in src/hooks/useDebugLogs.ts
- [x] T020 [US1] Ensure logs destination integration remains available in debug UI in src/components/Sidebar.tsx
- [x] T021 [US1] Ensure logs section layout behavior for grouped view in src/App.tsx
- [x] T022 [US1] Add Telemetry v1 viewer strings for filters/group/export UI in src/i18n/locales/en/translation.json

**Checkpoint**: User Story 1 is independently functional and testable (MVP).

---

## Phase 4: User Story 2 - Privacy-safe structured telemetry capture (Priority: P2)

**Goal**: Enforce canonical envelope + privacy constraints while instrumenting required lifecycle stages.

**Independent Test**: Emit representative events across required stages and verify schema compliance, taxonomy usage, and sensitive-data exclusion.

### Tests for User Story 2

- [x] T023 [P] [US2] Add backend privacy redaction tests for context and error fields in src-tauri/tests/telemetry/privacy_redaction.rs
- [x] T024 [P] [US2] Add backend schema conformance tests for required fields and closed enums in src-tauri/tests/telemetry/schema_conformance.rs

### Implementation for User Story 2

- [x] T025 [US2] Implement structured error taxonomy mapping and sanitized error payload builder in src-tauri/src/managers/debug_logs.rs
- [x] T026 [US2] Enforce restricted-data suppression rules before telemetry persistence in src-tauri/src/managers/debug_logs.rs
- [x] T027 [P] [US2] Instrument ui/system telemetry emissions in src-tauri/src/lib.rs
- [x] T028 [P] [US2] Instrument command-level telemetry emissions in src-tauri/src/commands/mod.rs
- [x] T029 [P] [US2] Instrument audio/asr/post-process telemetry emissions in src-tauri/src/managers/transcription.rs
- [x] T030 [P] [US2] Instrument persistence/sync telemetry emissions in src-tauri/src/managers/history.rs
- [x] T031 [P] [US2] Instrument notes sync telemetry emissions in src-tauri/src/managers/notes.rs
- [x] T032 [P] [US2] Instrument llm/qa telemetry emissions in src-tauri/src/managers/llm.rs
- [x] T033 [P] [US2] Instrument qa workflow telemetry emissions in src-tauri/src/managers/qa.rs
- [x] T034 [P] [US2] Instrument tts lifecycle telemetry emissions in src-tauri/src/managers/tts.rs
- [x] T035 [P] [US2] Instrument local runtime telemetry emissions in src-tauri/src/local_llm/runtime.rs

**Checkpoint**: User Story 2 is independently functional and testable.

---

## Phase 5: User Story 3 - Reliable bounded retention and query API (Priority: P3)

**Goal**: Provide deterministic query behavior and bounded persisted retention across restarts.

**Independent Test**: Emit beyond capacity, restart app, query with filter combinations, and verify deterministic ordering plus oldest-first eviction.

### Tests for User Story 3

- [x] T036 [P] [US3] Add backend retention and restart-persistence tests in src-tauri/tests/telemetry/retention_persistence.rs
- [x] T037 [P] [US3] Add backend query filter and deterministic ordering tests in src-tauri/tests/telemetry/query_ordering.rs

### Implementation for User Story 3

- [x] T038 [US3] Implement telemetry store rehydrate and flush lifecycle hooks in src-tauri/src/managers/debug_logs.rs
- [x] T039 [US3] Implement query filtering for since_ts/level/stage/session_id/limit in src-tauri/src/commands/debug_logs.rs
- [x] T040 [US3] Implement clear-events command and dropped-count response behavior in src-tauri/src/commands/debug_logs.rs
- [x] T041 [US3] Enforce deterministic (`ts`,`seq`) sorting for query and export payloads in src-tauri/src/managers/debug_logs.rs
- [x] T042 [US3] Wire clear/query actions and dropped-count UX state in src/stores/debugLogStore.ts
- [x] T043 [US3] Render clear/reset and deterministic result states in src/components/settings/debug/LogsView.tsx
- [x] T044 [US3] Align telemetry contract and generated bindings with implemented query/export behavior in specs/023-telemetry-v1-signals/contracts/telemetry.openapi.yaml

**Checkpoint**: User Story 3 is independently functional and testable.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final validation, documentation, and quality checks across all stories.

- [x] T045 [P] Update telemetry validation and troubleshooting runbook steps in specs/023-telemetry-v1-signals/quickstart.md
- [x] T046 Record final implementation notes and gate outcomes in specs/023-telemetry-v1-signals/plan.md
- [x] T047 [P] Run full backend/frontend verification commands and log outcomes in specs/023-telemetry-v1-signals/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies.
- **Phase 2 (Foundational)**: Depends on Phase 1; blocks all user stories.
- **Phase 3 (US1)**: Depends on Phase 2.
- **Phase 4 (US2)**: Depends on Phase 2.
- **Phase 5 (US3)**: Depends on Phase 2.
- **Phase 6 (Polish)**: Depends on completed target user stories.

### User Story Dependencies

- **US1 (P1)**: Independent after foundational completion.
- **US2 (P2)**: Independent after foundational completion; does not require US1 completion.
- **US3 (P3)**: Independent after foundational completion; does not require US1/US2 completion.

### Within Each User Story

- Tests are authored before implementation and must fail before fixes.
- Data/contract behaviors are implemented before UI wiring that depends on them.
- Story checkpoint must pass before declaring story done.

### Parallel Opportunities

- Setup tasks marked `[P]` can run together.
- In US1, T014 and T015 run in parallel.
- In US2, instrumentation tasks T027-T035 run in parallel after T025-T026.
- In US3, T036 and T037 run in parallel.

---

## Parallel Example: User Story 1

```bash
Task: "T014 [US1] frontend filters/grouping interaction tests in src/test/telemetry/logs-grouping-filters.test.tsx"
Task: "T015 [US1] session timeline smoke test in src-tauri/tests/telemetry/session_timeline_smoke.rs"
```

## Parallel Example: User Story 2

```bash
Task: "T029 [US2] instrument audio/asr/post-process in src-tauri/src/managers/transcription.rs"
Task: "T030 [US2] instrument persistence/sync in src-tauri/src/managers/history.rs"
Task: "T034 [US2] instrument tts lifecycle in src-tauri/src/managers/tts.rs"
Task: "T035 [US2] instrument local runtime in src-tauri/src/local_llm/runtime.rs"
```

## Parallel Example: User Story 3

```bash
Task: "T036 [US3] retention/restart tests in src-tauri/tests/telemetry/retention_persistence.rs"
Task: "T037 [US3] query ordering/filter tests in src-tauri/tests/telemetry/query_ordering.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3 (US1).
3. Validate US1 independently before expanding scope.

### Incremental Delivery

1. Foundation ready (Phases 1-2).
2. Deliver US1 (MVP), verify, and stabilize.
3. Deliver US2, verify privacy/schema compliance.
4. Deliver US3, verify retention/query guarantees.
5. Complete polish phase and final validation.

### Parallel Team Strategy

1. Team completes Setup + Foundational together.
2. Then split by story:
   - Dev A: US1 UI/grouping/export
   - Dev B: US2 instrumentation/privacy
   - Dev C: US3 retention/query
3. Merge after each story checkpoint passes.
