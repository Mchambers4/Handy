---
description: "Task list for Local Notes with Ghost Typeahead"
---

# Tasks: Local Notes with Ghost Typeahead

**Input**: Design documents from `/specs/003-local-notes-ghost-typeahead/`
**Prerequisites**: plan.md (required), spec.md (required), research.md, data-model.md, contracts/

**Tests**: Include unit tests for suggestion acceptance, suggestion dismissal, and autosave debounce behavior.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Add CodeMirror 6 dependencies to package.json (package.json)
- [x] T002 Add Vitest + React Testing Library config and scripts (vite.config.ts, package.json, src/test/setup.ts)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

- [x] T003 Create notes database manager with migrations and CRUD in src-tauri/src/managers/notes.rs
- [x] T004 Add notes commands in src-tauri/src/commands/notes.rs and register NotesManager state in src-tauri/src/lib.rs
- [x] T005 Register notes commands in the invoke handler list in src-tauri/src/lib.rs
- [x] T006 Add notes command bindings and types in src/bindings.ts
- [x] T007 Define Note types and save-state types in src/lib/types.ts
- [x] T008 Add notes store and hook for CRUD + selection + save state in src/stores/notesStore.ts and src/hooks/useNotes.ts

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 1 - Fast Local Note Capture (Priority: P1) 🎯 MVP

**Goal**: Create a new note and start typing immediately in a plain-text editor with autosave.

**Independent Test**: Create a note, type, pause to autosave, close and reopen the app to confirm persistence.

### Tests for User Story 1

- [x] T009 [P] [US1] Add autosave debounce unit test for notes in src/components/notes/**tests**/notesAutosave.test.tsx

### Implementation for User Story 1

- [x] T010 [US1] Build CodeMirror-based plain-text editor with wrap and theme in src/components/notes/NotesEditor.tsx and src/components/notes/notesTheme.ts
- [x] T011 [US1] Implement autosave debounce (400 ms) and transient saving indicator in src/stores/notesStore.ts and src/components/notes/NotesView.tsx
- [x] T012 [US1] Create notes view container and wire it into the app shell in src/components/notes/NotesView.tsx and src/App.tsx

**Checkpoint**: User Story 1 is fully functional and testable independently

---

## Phase 4: User Story 2 - Notes List Management (Priority: P2)

**Goal**: View notes in a list, select a note to edit, and soft delete notes.

**Independent Test**: Create multiple notes, verify ordering, select a note, delete it, and confirm it disappears from the list.

### Implementation for User Story 2

- [x] T013 [US2] Implement notes list UI with create/select/delete actions in src/components/notes/NotesList.tsx
- [x] T014 [US2] Add list ordering and soft delete handling in src/stores/notesStore.ts
- [x] T015 [US2] Connect delete and selection flows in src/components/notes/NotesView.tsx

**Checkpoint**: User Stories 1 and 2 are functional and testable independently

---

## Phase 5: User Story 3 - Inline Ghost Suggestions (Priority: P3)

**Goal**: Show inline ghost text suggestions and allow accept/dismiss interactions.

**Independent Test**: Trigger a suggestion, accept with Tab, undo once, and dismiss with Esc or cursor move.

### Tests for User Story 3

- [x] T016 [P] [US3] Add suggestion accept/dismiss unit tests in src/components/notes/**tests**/ghostSuggestion.test.tsx

### Implementation for User Story 3

- [x] T017 [US3] Implement mock suggestion provider with dictionary + debounce and cancellation in src/lib/suggestions/mockSuggestionProvider.ts
- [x] T018 [US3] Render ghost text with CodeMirror decorations and update on cursor/selection changes in src/components/notes/NotesEditor.tsx
- [x] T019 [US3] Handle Tab accept and Esc dismiss with single-undo behavior in src/components/notes/NotesEditor.tsx

**Checkpoint**: All user stories are now independently functional

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [x] T020 [P] Document mocked suggestion behavior and swap strategy in README.md
- [x] T021 [P] Add e2e smoke test plan section to specs/003-local-notes-ghost-typeahead/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - User stories can proceed in parallel (if staffed)
  - Or sequentially in priority order (P1 → P2 → P3)
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - no dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational (Phase 2) - integrates with US1 data structures
- **User Story 3 (P3)**: Can start after Foundational (Phase 2) - integrates with US1 editor

### Parallel Opportunities

- Setup tasks T001 and T002 can run in parallel
- Foundational tasks T003-T008 can run in parallel where files do not overlap
- After Foundational completion, US1/US2/US3 can run in parallel by different owners
- Test tasks T009 and T016 can run in parallel with non-overlapping implementation work

---

## Parallel Example: User Story 1

```bash
Task: "Add autosave debounce unit test for notes in src/components/notes/__tests__/notesAutosave.test.tsx"
Task: "Build CodeMirror-based plain-text editor with wrap and theme in src/components/notes/NotesEditor.tsx and src/components/notes/notesTheme.ts"
```

---

## Parallel Example: User Story 2

```bash
Task: "Implement notes list UI with create/select/delete actions in src/components/notes/NotesList.tsx"
Task: "Add list ordering and soft delete handling in src/stores/notesStore.ts"
```

---

## Parallel Example: User Story 3

```bash
Task: "Add suggestion accept/dismiss unit tests in src/components/notes/__tests__/ghostSuggestion.test.tsx"
Task: "Implement mock suggestion provider with dictionary + debounce and cancellation in src/lib/suggestions/mockSuggestionProvider.ts"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (critical)
3. Complete Phase 3: User Story 1
4. Stop and validate User Story 1 independently

### Incremental Delivery

1. Setup + Foundational → foundation ready
2. User Story 1 → test independently → MVP
3. User Story 2 → test independently → notes management
4. User Story 3 → test independently → ghost suggestions
5. Polish tasks → documentation + e2e smoke plan
