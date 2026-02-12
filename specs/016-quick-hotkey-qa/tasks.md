# Tasks: Quick Hotkey Q&A Entry

**Input**: Design documents from `/specs/016-quick-hotkey-qa/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Add minimal scaffolding for quick-hotkey orchestration surfaces.

- [ ] T001 Add quick-hotkey interview activation payload types in src-tauri/src/commands/qa.rs
- [ ] T002 [P] Add frontend quick-hotkey activation payload typing in src/bindings.ts
- [ ] T003 [P] Add quick-hotkey activation listener scaffold in src/components/settings/history/HistorySettings.tsx

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Implement shared gesture state and backend/frontend plumbing required by all stories.

**⚠️ CRITICAL**: Complete this phase before any user story work.

- [ ] T004 Add transcribe press-timing tracker state in src-tauri/src/lib.rs
- [ ] T005 Implement shared gesture timing helpers in src-tauri/src/shortcut/handler.rs
- [ ] T006 Add reusable main-window focus helper usage path in src-tauri/src/lib.rs
- [ ] T007 [P] Add first-needs-attention resolver helper in src-tauri/src/managers/history.rs
- [ ] T008 [P] Wire quick-hotkey activation event registration in src-tauri/src/lib.rs

**Checkpoint**: Foundational gesture + event infrastructure is ready.

---

## Phase 3: User Story 1 - Preserve Push-to-Talk Recording (Priority: P1) 🎯 MVP

**Goal**: Keep hold-to-record behavior unchanged and deterministic while adding tap classification.

**Independent Test**: Hold the transcribe hotkey for >250ms and verify normal start/stop transcription with no Q&A auto-navigation.

- [ ] T009 [US1] Implement 250ms hold-vs-tap classification for transcribe interactions in src-tauri/src/shortcut/handler.rs
- [ ] T010 [US1] Route hold interactions through existing push-to-talk start/stop path in src-tauri/src/shortcut/handler.rs
- [ ] T011 [US1] Preserve cancel shortcut and recording stop cleanup behavior in src-tauri/src/actions.rs

**Checkpoint**: Long-hold transcription behavior remains intact.

---

## Phase 4: User Story 2 - Quick Press Enters Q&A Workflow (Priority: P1)

**Goal**: Quick tap focuses app, selects first needs-attention recording, and enters interview mode like Answer Questions.

**Independent Test**: With at least one needs-attention recording, quick tap once and verify focus + select/expand + interview mode activation.

- [ ] T012 [US2] Implement quick-tap target resolution using needs-attention queue ordering in src-tauri/src/managers/history.rs
- [ ] T013 [US2] Implement quick-tap orchestration (focus + target + emit activation event) in src-tauri/src/shortcut/handler.rs
- [ ] T014 [US2] Emit/consume quick-hotkey interview activation event contract in src-tauri/src/commands/qa.rs
- [ ] T015 [US2] Handle activation event to select/expand target and enter interview mode in src/components/settings/history/HistorySettings.tsx
- [ ] T016 [P] [US2] Add store helpers for interview activation idempotency in src/stores/historyUiStore.ts

**Checkpoint**: Quick tap enters Q&A flow for first needs-attention target.

---

## Phase 5: User Story 3 - Prevent Gesture Conflict Between Hold and Tap (Priority: P2)

**Goal**: Enforce strict no-op/ignore rules and prevent duplicate activations under rapid taps.

**Independent Test**: Verify quick tap does nothing when no target; verify quick tap is ignored while recording; verify rapid taps do not create duplicate interview activations.

- [ ] T017 [US3] Implement strict no-target no-op branch for quick tap in src-tauri/src/shortcut/handler.rs
- [ ] T018 [US3] Implement active-recording quick-tap ignore branch in src-tauri/src/shortcut/handler.rs
- [ ] T019 [US3] Add backend rapid-tap dedupe guard for activation emission in src-tauri/src/shortcut/handler.rs
- [ ] T020 [US3] Add frontend duplicate activation guard in src/components/settings/history/HistorySettings.tsx
- [ ] T021 [US3] Add classification/no-op reason logging for observability in src-tauri/src/shortcut/handler.rs

**Checkpoint**: Hold/tap workflows are mutually exclusive and stable under edge conditions.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Validate and document behavior across all stories.

- [ ] T022 [P] Run quickstart validation steps in specs/016-quick-hotkey-qa/quickstart.md
- [ ] T023 [P] Document final behavior notes and edge-case outcomes in specs/016-quick-hotkey-qa/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies.
- **Phase 2 (Foundational)**: Depends on Phase 1; blocks all user stories.
- **Phase 3 (US1)**: Depends on Phase 2.
- **Phase 4 (US2)**: Depends on Phase 2 (can proceed after US1 checkpoint recommended).
- **Phase 5 (US3)**: Depends on Phase 3 and Phase 4.
- **Phase 6 (Polish)**: Depends on all user stories.

### User Story Dependencies

- **US1 (P1)**: Independent after Foundational; establishes hold behavior baseline.
- **US2 (P1)**: Independent after Foundational; consumes shared resolver/event plumbing.
- **US3 (P2)**: Depends on US1 + US2 behavior paths to harden conflict handling.

### Within Each User Story

- Implement backend routing before frontend UI/store reactions.
- Complete target resolution before activation event handling.
- Add dedupe/guard logic after primary behavior works.

### Parallel Opportunities

- **Setup**: T002 and T003 can run in parallel after T001.
- **Foundational**: T007 and T008 can run in parallel after T004-T006 begin.
- **US2**: T016 can run in parallel with T013-T015 once event contract shape is fixed.
- **Polish**: T022 and T023 can run in parallel.

---

## Parallel Example: User Story 1

- T009 [US1] Implement 250ms hold-vs-tap classification for transcribe interactions in src-tauri/src/shortcut/handler.rs
- T011 [US1] Preserve cancel shortcut and recording stop cleanup behavior in src-tauri/src/actions.rs

## Parallel Example: User Story 2

- T013 [US2] Implement quick-tap orchestration (focus + target + emit activation event) in src-tauri/src/shortcut/handler.rs
- T016 [P] [US2] Add store helpers for interview activation idempotency in src/stores/historyUiStore.ts

## Parallel Example: User Story 3

- T019 [US3] Add backend rapid-tap dedupe guard for activation emission in src-tauri/src/shortcut/handler.rs
- T020 [US3] Add frontend duplicate activation guard in src/components/settings/history/HistorySettings.tsx

---

## Implementation Strategy

### MVP First (US1)

1. Complete Setup + Foundational.
2. Implement US1 (T009-T011) and verify hold recording remains intact.
3. Validate no regression in normal push-to-talk behavior.

### Incremental Delivery

1. Deliver US1 baseline invariants.
2. Deliver US2 quick-tap Q&A entry flow.
3. Deliver US3 conflict/edge hardening.
4. Finish with Polish validation and documentation updates.

### Team Parallelization

1. One developer handles backend shortcut/manager tasks (T004-T005, T009, T012-T013, T017-T019, T021).
2. One developer handles frontend history/store tasks (T003, T015-T016, T020).
3. Shared pass for validation/docs (T022-T023).
