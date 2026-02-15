# Tasks: In-App Debug Log View

**Input**: Design documents from `/specs/022-debug-log-view/`  
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: No new test-authoring tasks are included because the specification does not explicitly require TDD or new automated tests.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Every task includes an exact file path

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare feature scaffolding and documentation anchors.

- [ ] T001 Create debug logs implementation task scaffold in specs/022-debug-log-view/tasks.md
- [ ] T002 [P] Align quickstart validation steps for debug logs workflow in specs/022-debug-log-view/quickstart.md
- [ ] T003 [P] Align debug logs contract metadata and operation naming in specs/022-debug-log-view/contracts/debug-logs.openapi.yaml

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure required before user stories can be implemented.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [x] T004 Define `DiagnosticEvent`, `Severity`, and `LogsFeedSnapshot` backend types in src-tauri/src/managers/debug_logs.rs
- [x] T005 Implement bounded in-memory `LogSessionBuffer` with oldest-first eviction in src-tauri/src/managers/debug_logs.rs
- [x] T006 Implement flat tag taxonomy source and fallback-tag normalization in src-tauri/src/managers/debug_logs.rs
- [x] T007 Implement severity normalization to `debug|info|warn|error` in src-tauri/src/managers/debug_logs.rs
- [x] T008 Add manager APIs for snapshot retrieval and stream subscription in src-tauri/src/managers/debug_logs.rs
- [x] T009 Expose debug-log commands (`get_snapshot`, `get_taxonomy`, `subscribe`) in src-tauri/src/commands/debug_logs.rs
- [x] T010 Register debug-log manager and command handlers in src-tauri/src/lib.rs
- [x] T011 Regenerate frontend command bindings for debug-log commands in src/bindings.ts
- [x] T012 Add frontend `DebugLogStore` state model for events/filter selections in src/stores/debugLogStore.ts

**Checkpoint**: Foundation ready - user story implementation can begin.

---

## Phase 3: User Story 1 - View active diagnostic feed (Priority: P1) 🎯 MVP

**Goal**: Provide a debug-only sidebar logs destination with live scrolling feed as primary in-app diagnostics view.

**Independent Test**: Enable debug mode, open Logs from sidebar, and verify live events appear in a scrolling feed without manual refresh.

### Implementation for User Story 1

- [x] T013 [US1] Add debug-mode-gated Logs sidebar entry in src/components/Sidebar.tsx
- [x] T014 [US1] Wire Logs route/view registration in src/App.tsx
- [x] T015 [P] [US1] Create Logs view shell with live feed container in src/components/settings/debug/LogsView.tsx
- [x] T016 [P] [US1] Implement hook for snapshot load + live stream subscription in src/hooks/useDebugLogs.ts
- [x] T017 [US1] Connect `useDebugLogs` to `debugLogStore` append/update behavior in src/stores/debugLogStore.ts
- [x] T018 [US1] Implement chronological scrolling feed rendering with empty state in src/components/settings/debug/LogsView.tsx
- [x] T019 [US1] Add i18n labels for Logs nav/view/empty-state text in src/i18n/locales/en/translation.json
- [x] T020 [US1] Ensure Logs destination is hidden when debug mode is disabled in src/components/Sidebar.tsx

**Checkpoint**: User Story 1 is independently functional and shippable as MVP.

---

## Phase 4: User Story 2 - Filter diagnostics by severity and tag (Priority: P2)

**Goal**: Add deterministic multi-select severity/tag filtering to isolate diagnostic signals quickly.

**Independent Test**: Generate mixed severity/tag logs and verify OR-within-set + AND-across-sets filtering behavior.

### Implementation for User Story 2

- [x] T021 [US2] Add `LogFilterState` selectors/actions in src/stores/debugLogStore.ts
- [x] T022 [US2] Implement filtered feed derivation with OR-severity, OR-tag, AND-between logic in src/stores/debugLogStore.ts
- [x] T023 [P] [US2] Add multi-select severity filter UI controls in src/components/settings/debug/LogsView.tsx
- [x] T024 [P] [US2] Add multi-select tag filter UI controls in src/components/settings/debug/LogsView.tsx
- [x] T025 [US2] Populate filter option lists from snapshot taxonomy/severity in src/hooks/useDebugLogs.ts
- [x] T026 [US2] Bind filter controls to store actions and filtered feed rendering in src/components/settings/debug/LogsView.tsx
- [x] T027 [US2] Implement explicit no-match state and reset-filters action in src/components/settings/debug/LogsView.tsx
- [x] T028 [US2] Add i18n labels for filter controls and no-match state in src/i18n/locales/en/translation.json

**Checkpoint**: User Stories 1 and 2 both work independently.

---

## Phase 5: User Story 3 - Use standardized flat tag taxonomy (Priority: P3)

**Goal**: Enforce taxonomy consistency for all visible events and expose approved tags in one flat list.

**Independent Test**: Validate visible events use approved tags (or fallback) and tag filter options match the approved flat taxonomy.

### Implementation for User Story 3

- [x] T029 [US3] Define initial approved flat taxonomy list covering feature/operational/architectural concerns in src-tauri/src/managers/debug_logs.rs
- [x] T030 [US3] Normalize incoming non-taxonomy tags to fallback tag during event ingestion in src-tauri/src/managers/debug_logs.rs
- [x] T031 [US3] Return taxonomy values via `getDebugLogTaxonomy` command payload in src-tauri/src/commands/debug_logs.rs
- [x] T032 [US3] Display taxonomy-derived flat tag options in one list in src/components/settings/debug/LogsView.tsx
- [x] T033 [US3] Add taxonomy/fallback labels for UI display text in src/i18n/locales/en/translation.json
- [x] T034 [US3] Update feature contract examples for taxonomy and fallback behavior in specs/022-debug-log-view/contracts/debug-logs.openapi.yaml

**Checkpoint**: All user stories are independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final consistency, quality validation, and readiness checks across all stories.

- [x] T035 [P] Run backend verification for debug-log manager/commands and record notes in specs/022-debug-log-view/quickstart.md
- [x] T036 [P] Run frontend verification for Logs view/filter behaviors and record notes in specs/022-debug-log-view/quickstart.md
- [x] T037 Verify generated bindings and imports remain consistent with debug-log commands in src/bindings.ts
- [x] T038 Update quickstart with final validation outcomes and known limitations in specs/022-debug-log-view/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately.
- **Foundational (Phase 2)**: Depends on Setup completion - blocks all user stories.
- **User Stories (Phases 3-5)**: Depend on Foundational completion.
- **Polish (Phase 6)**: Depends on completion of all selected user stories.

### User Story Dependencies

- **US1 (P1)**: Starts after Phase 2; no dependency on US2/US3.
- **US2 (P2)**: Starts after Phase 2 and builds on US1 logs view surface.
- **US3 (P3)**: Starts after Phase 2; integrates with US1/US2 ingestion and filter option flow.

### Within Each User Story

- Backend/domain logic before UI binding.
- Hook/store wiring before final view-state interactions.
- i18n text updates before final validation run.

### Story Completion Order

1. **US1 (MVP)**
2. **US2**
3. **US3**

---

## Parallel Opportunities

- Setup tasks `T002` and `T003` can run in parallel.
- Foundational backend tasks `T005`, `T006`, and `T007` can run in parallel after type definitions.
- In US1, `T015` and `T016` can run in parallel.
- In US2, `T023` and `T024` can run in parallel.
- In Polish, `T035` and `T036` can run in parallel.

## Parallel Example: User Story 1

```bash
Task: "T015 [US1] Create Logs view shell in src/components/settings/debug/LogsView.tsx"
Task: "T016 [US1] Implement snapshot/stream hook in src/hooks/useDebugLogs.ts"
```

## Parallel Example: User Story 2

```bash
Task: "T023 [US2] Add severity filter controls in src/components/settings/debug/LogsView.tsx"
Task: "T024 [US2] Add tag filter controls in src/components/settings/debug/LogsView.tsx"
```

## Parallel Example: User Story 3

```bash
Task: "T030 [US3] Normalize unknown tags to fallback in src-tauri/src/managers/debug_logs.rs"
Task: "T034 [US3] Update contract examples in specs/022-debug-log-view/contracts/debug-logs.openapi.yaml"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3 (US1).
3. Validate US1 independently in debug mode.
4. Demo/deploy MVP diagnostics visibility.

### Incremental Delivery

1. Deliver US1 (live feed + debug-gated Logs view).
2. Deliver US2 (filtering behavior).
3. Deliver US3 (taxonomy enforcement).
4. Complete polish validations.

### Parallel Team Strategy

1. Team completes Setup + Foundational together.
2. Then split by story or layer:
   - Developer A: US1 route/sidebar/view shell.
   - Developer B: US2 filter/store logic.
   - Developer C: US3 taxonomy and normalization backend.
3. Merge and validate in Phase 6.

---

## Notes

- [P] tasks are scoped to different files or independent verification work.
- [US#] labels map tasks to user stories for traceability.
- Each story includes an independent test criterion and checkpoint.
- Tasks intentionally avoid persistence/export features outside current spec scope.
