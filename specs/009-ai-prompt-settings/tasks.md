# Tasks: AI Prompt Settings

**Input**: Design documents from `/specs/009-ai-prompt-settings/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Not requested for this feature.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Capture current QA prompt defaults in src-tauri/src/settings.rs (mirror hard-coded templates from src-tauri/src/local_llm/qa.rs)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

- [x] T002 Add qa_question_prompt, qa_report_prompt, qa_prompts_updated_at to AppSettings with defaults in src-tauri/src/settings.rs
- [x] T003 [P] Add prompt validation helpers (non-empty, <= 8000 chars) and default backfill in src-tauri/src/settings.rs
- [x] T004 [P] Implement change_qa_question_prompt_setting and change_qa_report_prompt_setting commands in src-tauri/src/shortcut/mod.rs
- [x] T005 [P] Register new commands in src-tauri/src/lib.rs and update bindings in src/bindings.ts

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Edit Prompts in Debug UI (Priority: P1) 🎯 MVP

**Goal**: Add debug UI fields so users can edit and save the Q and A prompt and report prompt.

**Independent Test**: Edit both prompts in Debug settings and confirm the saved values appear immediately in the UI.

### Implementation for User Story 1

- [x] T006 [P] [US1] Add settingsStore update handlers for qa_question_prompt and qa_report_prompt in src/stores/settingsStore.ts
- [x] T007 [P] [US1] Create a prompt editor component in src/components/settings/debug/QaPromptSettings.tsx with validation and error display
- [x] T008 [US1] Wire QaPromptSettings into src/components/settings/debug/DebugSettings.tsx and add labels in src/i18n/locales/en/translation.json

**Checkpoint**: User Story 1 is fully functional and testable independently

---

## Phase 4: User Story 2 - Use Updated Prompts in Pipelines (Priority: P2)

**Goal**: Ensure Q and A and report generation pipelines use the saved prompt templates.

**Independent Test**: Save a distinct prompt and confirm the next Q and A request and report generation reflect it.

### Implementation for User Story 2

- [x] T009 [P] [US2] Add prompt template rendering helper in src-tauri/src/local_llm/qa.rs (replace {{transcript}}, {{qa_block}}, {{turn_index}})
- [x] T010 [US2] Update run_question_prompt(\_server) and run_final_prompt(\_server) in src-tauri/src/local_llm/qa.rs to use settings templates
- [x] T011 [US2] Pass prompt templates from settings in src-tauri/src/actions.rs and src-tauri/src/commands/qa.rs

**Checkpoint**: User Story 2 works independently with saved prompts

---

## Phase 5: User Story 3 - Persist Prompt Settings (Priority: P3)

**Goal**: Persist prompt edits locally and restore them on app startup.

**Independent Test**: Save prompts, restart the app, and confirm the Debug UI restores the saved values.

### Implementation for User Story 3

- [x] T012 [US3] Update settings load/backfill behavior for prompt fields in src-tauri/src/settings.rs to ensure persistence across restarts

**Checkpoint**: User Story 3 is independently testable

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T013 [P] Run quickstart validation steps in specs/009-ai-prompt-settings/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
- **Polish (Phase 6)**: Depends on desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational - no dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational - uses settings created in P1/Foundation
- **User Story 3 (P3)**: Can start after Foundational - validates persistence of settings

### Parallel Opportunities

- T003, T004, T005 can run in parallel after T002
- T006 and T007 can run in parallel within User Story 1
- T009 can run in parallel with User Story 1 tasks once Foundation is complete

---

## Parallel Example: User Story 1

```bash
Task: "Add settingsStore update handlers for qa_question_prompt and qa_report_prompt in src/stores/settingsStore.ts"
Task: "Create a prompt editor component in src/components/settings/debug/QaPromptSettings.tsx with validation and error display"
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
2. Add User Story 1 → validate
3. Add User Story 2 → validate
4. Add User Story 3 → validate
5. Run polish tasks

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence
