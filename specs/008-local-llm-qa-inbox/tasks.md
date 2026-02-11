# Tasks: Local LLM Q&A Inbox Smoke Test (Threaded)

**Input**: Design documents from `/specs/008-local-llm-qa-inbox/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Include minimal unit tests for thread idempotency, QA append formatting, and model-path error handling (per spec).

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Create QA module stubs in src-tauri/src/managers/qa.rs and src-tauri/src/local_llm/qa.rs

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

- [x] T002 Add qa_threads and qa_entries migrations in src-tauri/src/managers/history.rs
- [x] T003 Implement QAManager data access and idempotency helpers in src-tauri/src/managers/qa.rs
- [x] T004 Wire QAManager into app state in src-tauri/src/managers/mod.rs and src-tauri/src/lib.rs
- [x] T005 Add local LLM prompt runner helpers in src-tauri/src/local_llm/qa.rs and export in src-tauri/src/local_llm/mod.rs
- [x] T006 Create QA Tauri commands module in src-tauri/src/commands/qa.rs and register in src-tauri/src/commands/mod.rs and src-tauri/src/lib.rs
- [x] T007 Update shared types and bindings for QA commands in src/lib/types.ts and src/bindings.ts

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Auto-Queue First Question (Priority: P1)

**Goal**: Auto-create a thread and queue the first question when a transcript is saved.

**Independent Test**: Save a new transcript and verify the Inbox shows a pending question or ready-for-final status.

### Implementation for User Story 1

- [x] T008 [US1] Return history entry id on save in src-tauri/src/managers/history.rs and propagate in src-tauri/src/actions.rs
- [x] T009 [US1] Create/reuse thread on transcript save and run question prompt in src-tauri/src/managers/qa.rs and src-tauri/src/actions.rs
- [x] T010 [US1] Implement list_qa_threads command response in src-tauri/src/commands/qa.rs
- [x] T011 [US1] Add Inbox sidebar entry and list view in src/components/Sidebar.tsx and src/components/inbox/InboxView.tsx
- [x] T012 [US1] Add Inbox store/hook to load thread list and react to events in src/stores/qaInboxStore.ts and src/hooks/useQaInbox.ts

**Checkpoint**: User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - Answer and Complete One Q&A Loop (Priority: P2)

**Goal**: Record one answer, append Q&A to the transcript, and generate a draft narrative.

**Independent Test**: Open a needs-answer thread, record one answer, and verify Q&A append plus draft-ready status.

### Tests for User Story 2

- [x] T013 [P] [US2] Add unit test for thread creation/idempotency in src-tauri/src/managers/qa_tests.rs
- [x] T014 [P] [US2] Add unit test for QA entry append formatting in src-tauri/src/managers/qa_tests.rs
- [x] T015 [P] [US2] Add unit test for invalid model path -> error status in src-tauri/src/local_llm/qa_tests.rs

### Implementation for User Story 2

- [x] T016 [US2] Implement get_qa_thread command (with QA entries) in src-tauri/src/commands/qa.rs
- [x] T017 [US2] Implement start_qa_answer_recording command and hook to recording pipeline in src-tauri/src/commands/qa.rs and src-tauri/src/actions.rs
- [x] T018 [US2] Persist QAEntry and append Q&A block to transcript text in src-tauri/src/managers/qa.rs and src-tauri/src/managers/history.rs
- [x] T019 [US2] Run question prompt after answer and final prompt on sentinel in src-tauri/src/local_llm/qa.rs and src-tauri/src/managers/qa.rs
- [x] T020 [US2] Render Inbox detail view with question text, Record Answer button, and status in src/components/inbox/InboxDetail.tsx and src/components/inbox/InboxView.tsx
- [x] T021 [US2] Surface model/path errors in thread status and UI in src-tauri/src/managers/qa.rs and src/components/inbox/InboxDetail.tsx
- [x] T022 [US2] Add prompt/run logging fields in src-tauri/src/local_llm/qa.rs
- [x] T023 [US2] Regenerate bindings/types after adding QA commands in src/bindings.ts and src/lib/types.ts

**Checkpoint**: User Story 2 should be fully functional and testable independently

---

## Phase 5: User Story 3 - Inbox Visibility and Recovery (Priority: P3)

**Goal**: Make Inbox state recoverable and provide a manual re-run path.

**Independent Test**: Restart the app and confirm Inbox thread status matches persisted state.

### Implementation for User Story 3

- [x] T024 [US3] Emit qa-thread-updated events on thread/entry changes in src-tauri/src/managers/qa.rs
- [x] T025 [US3] Reload Inbox on app start and qa-thread-updated in src/hooks/useQaInbox.ts and src/stores/qaInboxStore.ts
- [x] T026 [US3] Add manual rerun button for captured/error threads in src/components/inbox/InboxDetail.tsx and command in src-tauri/src/commands/qa.rs
- [x] T027 [US3] Add Inbox i18n strings in src/i18n/locales/en/translation.json and mirror keys in src/i18n/locales/\*/translation.json

**Checkpoint**: User Story 3 should be fully functional and testable independently

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [x] T028 [P] Align quickstart steps with final UI labels in specs/008-local-llm-qa-inbox/quickstart.md
- [x] T029 [P] Link the smoke-test quickstart from README.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - blocks all user stories
- **User Stories (Phase 3+)**: Depend on Foundational completion
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Depends on Phase 2 only
- **User Story 2 (P2)**: Depends on Phase 2 only
- **User Story 3 (P3)**: Depends on Phase 2 only

---

## Parallel Execution Examples

### User Story 1

- T009 Create/reuse thread on transcript save in src-tauri/src/managers/qa.rs
- T011 Add Inbox list view in src/components/inbox/InboxView.tsx
- T012 Add Inbox store/hook in src/stores/qaInboxStore.ts and src/hooks/useQaInbox.ts

### User Story 2

- T013 Unit test for idempotency in src-tauri/src/managers/qa_tests.rs
- T014 Unit test for QA append formatting in src-tauri/src/managers/qa_tests.rs
- T015 Unit test for invalid model path in src-tauri/src/local_llm/qa_tests.rs

### User Story 3

- T024 Emit qa-thread-updated events in src-tauri/src/managers/qa.rs
- T027 Add Inbox i18n strings in src/i18n/locales/en/translation.json

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational
3. Complete Phase 3: User Story 1
4. Validate User Story 1 independently

### Incremental Delivery

1. Setup + Foundational
2. User Story 1 (MVP)
3. User Story 2
4. User Story 3
5. Polish
