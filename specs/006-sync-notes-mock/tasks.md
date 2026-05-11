# Tasks: Notes Sync to Mock Server

**Input**: Design documents from `/specs/006-sync-notes-mock/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 [P] Confirm notes sync contract matches required fields in specs/006-sync-notes-mock/contracts/notes-sync-openapi.yaml
- [x] T002 [P] Align quickstart steps with final UX labels in specs/006-sync-notes-mock/quickstart.md

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

- [x] T003 Extend notes DB migration with sync fields in src-tauri/src/managers/notes.rs
- [x] T004 Update Note struct and row mapping for sync fields in src-tauri/src/managers/notes.rs
- [x] T005 Initialize sync defaults on note creation in src-tauri/src/managers/notes.rs
- [x] T006 Regenerate note bindings to include sync fields in src/bindings.ts

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Notes Auto-Sync to Mock Server (Priority: P1) 🎯 MVP

**Goal**: Auto-sync notes to the mock server using shared history sync settings and cadence.

**Independent Test**: Create a note, wait for sync cycle, and verify it is sent and marked as synced.

### Implementation for User Story 1

- [x] T007 [US1] Add query to fetch pending/failed notes in src-tauri/src/managers/notes.rs
- [x] T008 [US1] Implement mocked note sync path in src-tauri/src/managers/notes.rs
- [x] T009 [US1] Implement real note sync POST to /notes/sync in src-tauri/src/managers/notes.rs
- [x] T010 [US1] Update note sync status and emit notes-sync-updated in src-tauri/src/managers/notes.rs
- [x] T011 [US1] Trigger notes sync on startup + interval in src-tauri/src/lib.rs

**Checkpoint**: User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - See Note Sync Status (Priority: P2)

**Goal**: Display per-note sync status in the notes list and update without restart.

**Independent Test**: Populate notes with mixed statuses and verify list indicators update after sync.

### Implementation for User Story 2

- [x] T012 [US2] Extend note type usage to include sync fields in src/lib/types.ts
- [x] T013 [US2] Update notes store to handle sync fields in src/stores/notesStore.ts
- [x] T014 [US2] Listen for notes-sync-updated and refresh notes in src/stores/notesStore.ts
- [x] T015 [US2] Render sync status indicator in notes list rows in src/components/notes/NotesList.tsx

**Checkpoint**: User Stories 1 and 2 should both work independently

---

## Phase 5: User Story 3 - Retry Failed Note Sync (Priority: P3)

**Goal**: Allow manual retry for failed note syncs and ensure retries update status.

**Independent Test**: Force a failed sync, trigger retry, and confirm status changes.

### Implementation for User Story 3

- [x] T016 [US3] Add notes retry sync command in src-tauri/src/commands/notes.rs
- [x] T017 [US3] Register notes retry command in src-tauri/src/lib.rs
- [x] T018 [US3] Add bindings for notes retry command in src/bindings.ts
- [x] T019 [US3] Add retry action in src/stores/notesStore.ts
- [x] T020 [US3] Add retry UI for failed notes in src/components/notes/NotesList.tsx

**Checkpoint**: All user stories should now be independently functional

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [x] T021 [P] Update quickstart expectations after implementation in specs/006-sync-notes-mock/quickstart.md
- [ ] T022 Run quickstart validation steps in specs/006-sync-notes-mock/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: Depend on Foundational phase completion
- **Polish (Phase 6)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2)
- **User Story 2 (P2)**: Can start after Foundational (Phase 2)
- **User Story 3 (P3)**: Can start after Foundational (Phase 2)

### Parallel Opportunities

- T001 and T002 can run in parallel.
- T007 through T011 are sequential within src-tauri/src/managers/notes.rs except T011.
- T012 and T015 can proceed after T013/T014 are complete.
- T016 and T017 must be done before T018; T019 before T020.

---

## Parallel Example: User Story 1

```bash
Task: "Add query to fetch pending/failed notes in src-tauri/src/managers/notes.rs"
Task: "Implement mocked note sync path in src-tauri/src/managers/notes.rs"
```

---

## Parallel Example: User Story 2

```bash
Task: "Extend note type usage to include sync fields in src/lib/types.ts"
Task: "Render sync status indicator in notes list rows in src/components/notes/NotesList.tsx"
```

---

## Parallel Example: User Story 3

```bash
Task: "Add notes retry sync command in src-tauri/src/commands/notes.rs"
Task: "Add retry UI for failed notes in src/components/notes/NotesList.tsx"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational
3. Complete Phase 3: User Story 1
4. Validate User Story 1 independently

### Incremental Delivery

1. Complete Setup + Foundational
2. Add User Story 1 → Validate
3. Add User Story 2 → Validate
4. Add User Story 3 → Validate
5. Finish with Polish tasks

### Parallel Team Strategy

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1
   - Developer B: User Story 2
   - Developer C: User Story 3
