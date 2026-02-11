# Tasks: Transcript History Sync Status

**Input**: Design documents from `/specs/002-history-sync-status/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Included (requested in feature specification Test Plan)

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 [P] Review and align the sync endpoint contract in specs/002-history-sync-status/contracts/history-sync.openapi.json
- [x] T002 [P] Update quickstart validation steps in specs/002-history-sync-status/quickstart.md

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

- [x] T003 Add SQLite migration columns for sync fields in src-tauri/src/managers/history.rs
- [x] T004 Update HistoryEntry mapping and queries to include sync fields in src-tauri/src/managers/history.rs
- [x] T005 [P] Add sync settings fields and defaults in src-tauri/src/settings.rs and src-tauri/resources/default_settings.json
- [x] T006 [P] Extend bindings and types for sync fields and trigger_sync_now in src/bindings.ts
- [x] T007 Add trigger_sync_now command wiring in src-tauri/src/commands/history.rs and src-tauri/src/lib.rs
- [x] T008 [P] Add migration default tests for sync columns in src-tauri/src/managers/history.rs

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 1 - See Sync Status in History (Priority: P1) 🎯 MVP

**Goal**: Show a color-coded status indicator for each History entry.

**Independent Test**: Load History entries with synced, failed, and pending statuses and verify indicator mapping.

### Tests for User Story 1

- [x] T009 [P] [US1] Add UI rendering test notes in specs/002-history-sync-status/quickstart.md

### Implementation for User Story 1

- [x] T010 [US1] Render sync status dot based on entry.sync_status in src/components/settings/history/HistorySettings.tsx

**Checkpoint**: User Story 1 is independently functional

---

## Phase 4: User Story 2 - Status Updates After Sync (Priority: P2)

**Goal**: Update indicators when sync attempts complete without restarting the app.

**Independent Test**: Trigger a sync attempt and observe the entry update in the open History view.

### Tests for User Story 2

- [x] T011 [P] [US2] Add unit test for sync status updates (success/failure) in src-tauri/src/managers/history.rs

### Implementation for User Story 2

- [x] T012 [US2] Implement sync scan and sequential processing with retry/backoff in src-tauri/src/managers/history.rs
- [x] T013 [US2] Emit history-sync-updated events and update sync fields in src-tauri/src/managers/history.rs
- [x] T014 [US2] Schedule auto-sync on app start/interval and call from trigger_sync_now in src-tauri/src/lib.rs and src-tauri/src/commands/history.rs
- [x] T015 [US2] Listen for history-sync-updated and update History state without full reload in src/components/settings/history/HistorySettings.tsx

**Checkpoint**: User Stories 1 and 2 are independently functional

---

## Phase 5: User Story 3 - Switch Mocked vs Real Sync (Priority: P3)

**Goal**: Toggle sync mode between mocked and real endpoint via settings without UI changes.

**Independent Test**: Toggle settings and verify sync behavior follows the selected mode.

### Tests for User Story 3

- [x] T016 [P] [US3] Add unit test for mocked vs real sync path selection in src-tauri/src/managers/history.rs

### Implementation for User Story 3

- [x] T017 [US3] Implement mocked sync handler in src-tauri/src/managers/history.rs
- [x] T018 [US3] Implement real endpoint POST and response handling in src-tauri/src/managers/history.rs

**Checkpoint**: All user stories independently functional

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [x] T019 [P] Add structured sync logging for success/failure paths in src-tauri/src/managers/history.rs
- [x] T020 Run quickstart validation and note outcomes in specs/002-history-sync-status/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Depends on Foundational
- **User Story 2 (P2)**: Depends on Foundational
- **User Story 3 (P3)**: Depends on Foundational

### Parallel Opportunities

- T001, T002, T005, T006, T008 can run in parallel
- User stories can proceed in parallel after Foundational, but T010 and T015 touch the same UI file and should be serialized

---

## Parallel Example: User Story 2

```bash
Task: "Add unit test for sync status updates in src-tauri/src/managers/history.rs"
Task: "Implement sync scan and sequential processing in src-tauri/src/managers/history.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational
3. Complete Phase 3: User Story 1
4. Validate via History list indicator mapping

### Incremental Delivery

1. Setup + Foundational
2. User Story 1 → Validate
3. User Story 2 → Validate
4. User Story 3 → Validate
5. Polish phase
