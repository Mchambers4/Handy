# Tasks: History screen refactor: split large component safely (pass 1)

**Input**: Design documents from `/specs/026-split-history-component/`  
**Prerequisites**: `plan.md` (required), `spec.md` (required), `research.md`, `data-model.md`, `contracts/history-screen-refactor.openapi.yaml`, `quickstart.md`

**Tests**: No new tests are required by the specification. Validation tasks below run existing checks and manual smoke flows.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story label (`[US1]`, `[US2]`, `[US3]`) for story-phase tasks only
- Every task includes a concrete file path

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare refactor scaffolding and execution checklist.

- [ ] T001 Create pass-1 module scaffold index in `src/components/settings/history/index.ts`
- [ ] T002 Create shared presentational prop/type contracts in `src/components/settings/history/historyViewTypes.ts`
- [ ] T003 Create refactor verification checklist section in `specs/026-split-history-component/quickstart.md`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish shared rendering plumbing before user-story extraction work.

**⚠️ CRITICAL**: No user story work begins until this phase is complete.

- [ ] T004 Add shared queue group metadata mapping (stable order/labels) in `src/components/settings/history/historyQueueGroupConfig.ts`
- [ ] T005 [P] Add shared History entry render callback contract in `src/components/settings/history/historyEntryRenderProps.ts`
- [ ] T006 Wire shared queue metadata + callback adapters in `src/components/settings/history/HistorySettings.tsx`
- [ ] T007 Capture baseline line-count + parity notes in `specs/026-split-history-component/research.md`

**Checkpoint**: Shared scaffolding is ready; story work can proceed.

---

## Phase 3: User Story 1 - Maintain behavior while refactoring (Priority: P1) 🎯 MVP

**Goal**: Extract mandatory hero + queue-group UI while preserving runtime behavior exactly.

**Independent Test**: Complete history smoke flow in `specs/026-split-history-component/quickstart.md` with unchanged outcomes.

### Implementation for User Story 1

- [ ] T008 [P] [US1] Extract active/summary hero presentational component to `src/components/settings/history/HistoryHeroSection.tsx`
- [ ] T009 [P] [US1] Extract reusable queue-group section renderer to `src/components/settings/history/HistoryQueueGroupSection.tsx`
- [ ] T010 [US1] Replace inlined hero JSX with `HistoryHeroSection` wiring in `src/components/settings/history/HistorySettings.tsx`
- [ ] T011 [US1] Replace repeated queue-group blocks with `HistoryQueueGroupSection` usage in `src/components/settings/history/HistorySettings.tsx`
- [ ] T012 [US1] Preserve command/event/polling semantics during extraction in `src/components/settings/history/HistorySettings.tsx`
- [ ] T013 [US1] Preserve queue order/labels and grouping parity in `src/components/settings/history/recordingsQueue.ts`
- [ ] T014 [US1] Run targeted history test command from `package.json` and record outcome in `specs/026-split-history-component/quickstart.md`
- [ ] T015 [US1] Run manual smoke parity checklist for US1 and record evidence in `specs/026-split-history-component/quickstart.md`

**Checkpoint**: Hero + queue extraction complete with user-visible behavior parity.

---

## Phase 4: User Story 2 - Improve maintainability of History UI (Priority: P2)

**Goal**: Reduce file size/cognitive load further while keeping exact public API compatibility.

**Independent Test**: Verify `HistorySettings.tsx` line-count reduction target and unchanged `HistoryEntryComponent` exported contract.

### Implementation for User Story 2

- [ ] T016 [P] [US2] Extract follow-up Q&A expanded panel presentational section to `src/components/settings/history/HistoryEntryFollowUpPanel.tsx`
- [ ] T017 [P] [US2] Extract draft/final report expanded panel presentational section to `src/components/settings/history/HistoryEntryReportPanel.tsx`
- [ ] T018 [US2] Integrate extracted entry panels without changing exported API in `src/components/settings/history/HistorySettings.tsx`
- [ ] T019 [US2] Verify exact `HistoryEntryComponent` and `HistoryEntryActionsHandle` export/signature compatibility in `src/components/settings/history/HistorySettings.tsx`
- [ ] T020 [US2] Update refactor notes with measured line-count reduction (>=30%) in `specs/026-split-history-component/research.md`
- [ ] T021 [US2] Run type/lint validation commands referenced in `package.json` and record outcomes in `specs/026-split-history-component/quickstart.md`

**Checkpoint**: Maintainability and size goals met while preserving external compatibility.

---

## Phase 5: User Story 3 - Preserve accessibility and interaction fidelity (Priority: P3)

**Goal**: Ensure keyboard/focus/ARIA semantics remain unchanged after extraction.

**Independent Test**: Execute keyboard-only interaction checks for menu and collapsed-entry activation from quickstart.

### Implementation for User Story 3

- [ ] T022 [US3] Verify and preserve more-menu role/aria/keyboard handlers in `src/components/settings/history/HistoryHeroSection.tsx`
- [ ] T023 [P] [US3] Verify and preserve collapsed-entry keyboard activation semantics in `src/components/settings/history/HistorySettings.tsx`
- [ ] T024 [US3] Verify focus restoration behavior after menu close in `src/components/settings/history/HistorySettings.tsx`
- [ ] T025 [US3] Execute accessibility and keyboard smoke checks and document results in `specs/026-split-history-component/quickstart.md`

**Checkpoint**: Accessibility and interaction fidelity verified with no regressions.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final parity lock and completion evidence across all stories.

- [ ] T026 [P] Reconcile unchanged command/event contract list against `specs/026-split-history-component/contracts/history-screen-refactor.openapi.yaml`
- [ ] T027 [P] Run final end-to-end quickstart validation and log final sign-off in `specs/026-split-history-component/quickstart.md`
- [ ] T028 Update implementation summary and completion notes in `specs/026-split-history-component/plan.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies; start immediately.
- **Phase 2 (Foundational)**: Depends on Phase 1; blocks all story work.
- **Phase 3 (US1)**: Depends on Phase 2; defines MVP delivery.
- **Phase 4 (US2)**: Depends on US1 completion for stable baseline extraction.
- **Phase 5 (US3)**: Depends on US1 completion; can run in parallel with late US2 tasks if no file conflicts.
- **Phase 6 (Polish)**: Depends on completed desired user stories.

### User Story Dependencies

- **US1 (P1)**: No dependency on other stories after foundational phase.
- **US2 (P2)**: Depends on US1 structural extraction baseline.
- **US3 (P3)**: Depends on US1 extracted components being in place; independent of US2 business logic.

### Within Each User Story

- Extract presentational components first.
- Wire components into `HistorySettings.tsx`.
- Validate behavior parity and record evidence.

---

## Parallel Execution Examples

### User Story 1

- [ ] T008 [P] [US1] Extract active/summary hero presentational component to `src/components/settings/history/HistoryHeroSection.tsx`
- [ ] T009 [P] [US1] Extract reusable queue-group section renderer to `src/components/settings/history/HistoryQueueGroupSection.tsx`

### User Story 2

- [ ] T016 [P] [US2] Extract follow-up Q&A expanded panel presentational section to `src/components/settings/history/HistoryEntryFollowUpPanel.tsx`
- [ ] T017 [P] [US2] Extract draft/final report expanded panel presentational section to `src/components/settings/history/HistoryEntryReportPanel.tsx`

### User Story 3

- [ ] T022 [US3] Verify and preserve more-menu role/aria/keyboard handlers in `src/components/settings/history/HistoryHeroSection.tsx`
- [ ] T023 [P] [US3] Verify and preserve collapsed-entry keyboard activation semantics in `src/components/settings/history/HistorySettings.tsx`

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3 (US1 mandatory extraction + parity validation).
3. Stop and validate MVP behavior parity before additional extraction.

### Incremental Delivery

1. Deliver US1 (safe extraction + parity lock).
2. Deliver US2 (further maintainability/size reduction, API lock).
3. Deliver US3 (a11y/interaction fidelity verification).
4. Finish with Phase 6 cross-cutting sign-off.

### Parallel Team Strategy

1. One developer completes foundational tasks.
2. After Phase 2:
   - Dev A: hero extraction (`T008`, `T010`)
   - Dev B: queue-group extraction (`T009`, `T011`)
3. After US1 baseline:
   - Dev A: follow-up panel extraction (`T016`, `T018`)
   - Dev B: report panel extraction (`T017`, `T018`)
   - Dev C: accessibility parity checks (`T022`–`T025`)

---

## Notes

- `[P]` tasks are limited to different files with no incomplete dependencies.
- User-story labels are applied only to user story phases.
- Tasks prioritize extraction-only mechanics to avoid behavior drift.
- Manual smoke evidence is recorded in `quickstart.md` for acceptance traceability.
