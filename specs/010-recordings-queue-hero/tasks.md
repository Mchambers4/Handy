---
description: "Task list for Recordings Queue Review Surface"
---

# Tasks: Recordings Queue Review Surface

**Input**: Design documents from `/specs/010-recordings-queue-hero/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Not requested

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: [ID] [P?] [Story] Description

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Create recordings queue helper module skeleton in src/components/settings/history/recordingsQueue.ts

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**Critical**: No user story work can begin until this phase is complete

- [x] T002 Implement FIFO hero selection and queue grouping helpers in src/components/settings/history/recordingsQueue.ts
- [x] T003 [P] De-emphasize sidebar styling and gate Debug visibility behind debug mode in src/components/Sidebar.tsx
- [x] T004 [P] Add base hero/queue visual styling in src/App.css

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 1 - See Next Required Action (Priority: P1) MVP

**Goal**: Surface a dominant hero that communicates the single next action and completion state.

**Independent Test**: Open the Recordings page with unanswered clarifications and verify the hero shows the oldest unanswered question and a single primary action; open with no clarifications and verify completion messaging.

### Implementation for User Story 1

- [x] T005 [US1] Refine hero layout in src/components/settings/history/HistorySettings.tsx without changing existing copy
- [x] T006 [US1] Wire hero state selection using helpers from src/components/settings/history/recordingsQueue.ts in src/components/settings/history/HistorySettings.tsx
- [x] T007 [US1] Ensure hero action remains a single dominant action using existing copy in src/components/settings/history/HistorySettings.tsx

**Checkpoint**: User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - Review the Work Queue (Priority: P2)

**Goal**: Present recordings as a status-driven queue with clear grouping and state labels.

**Independent Test**: Load a mix of threads across statuses and verify list grouping and labels without opening a thread.

### Implementation for User Story 2

- [x] T008 [US2] Refactor list rendering into grouped sections in src/components/settings/history/HistorySettings.tsx using queue helpers
- [x] T009 [US2] Add queue list styling (group headers, spacing, emphasis) in src/App.css
- [x] T010 [US2] Add per-entry state indicator derived from HistoryEntry fields in src/components/settings/history/HistorySettings.tsx

**Checkpoint**: User Story 2 should be fully functional and testable independently

---

## Phase 5: User Story 3 - Complete a Recording Review (Priority: P3)

**Goal**: Provide a consistent detail layout with transcript, Q&A, narrative, and copy actions with confirmation.

**Independent Test**: Open a thread and verify the three labeled sections, Q&A pairs with unanswered labels, and copy actions with confirmation when narrative exists.

### Implementation for User Story 3

- [x] T011 [US3] Update transcript, Q&A, and draft narrative sections in src/components/settings/history/HistorySettings.tsx to match the required layout and labels
- [x] T012 [US3] Render unanswered Q&A as "Not yet answered." and hide copy actions when narrative is empty in src/components/settings/history/HistorySettings.tsx
- [x] T013 [US3] Add copy narrative and full report actions with confirmation feedback in src/components/settings/history/HistorySettings.tsx

**Checkpoint**: All user stories should now be independently functional

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T014 [P] Validate quickstart checklist and update any steps if needed in specs/010-recordings-queue-hero/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - blocks all user stories
- **User Stories (Phase 3+)**: Depend on Foundational phase completion
- **Polish (Phase 6)**: Depends on desired user stories being complete

### User Story Dependencies

- **US1 (P1)**: Can start after Foundational - no dependencies on other stories
- **US2 (P2)**: Can start after Foundational - can proceed in parallel with US1
- **US3 (P3)**: Can start after Foundational - can proceed in parallel with US1/US2

### Parallel Opportunities

- T005 and T008 and T011 can proceed in parallel (separate sections/files)
- After T002/T003, US1/US2/US3 can proceed in parallel if staffed

---

## Parallel Example: User Story 1

```bash
Task: "Refine hero layout in src/components/settings/history/HistorySettings.tsx"
Task: "Add base hero/queue visual styling in src/App.css"
```

---

## Parallel Example: User Story 2

```bash
Task: "Create status pill component for queue items in src/components/settings/history/HistoryStatusPill.tsx"
Task: "Add queue list styling (group headers, spacing, emphasis) in src/App.css"
```

---

## Parallel Example: User Story 3

```bash
Task: "Update transcript, Q&A, and draft narrative sections in src/components/settings/history/HistorySettings.tsx"
Task: "Render unanswered Q&A as \"Not yet answered.\" in src/components/settings/history/HistorySettings.tsx"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational
3. Complete Phase 3: User Story 1
4. Validate User Story 1 independently

### Incremental Delivery

1. Setup + Foundational
2. US1 (MVP) -> validate
3. US2 -> validate
4. US3 -> validate
5. Polish

### Parallel Team Strategy

- Developer A: US1
- Developer B: US2
- Developer C: US3

---

## Notes

- All new UI copy must be English only.
- Hero prioritization uses the oldest unanswered question (FIFO) across all recordings.
- Queue grouping uses HistoryEntry fields (qa_status, qa_current_question, qa_thread_id) to map Needs attention, Ready for review, or Earlier/archived.
- Do not modify existing hero messaging copy; adjust layout only.
- Do not use or modify Inbox components.
