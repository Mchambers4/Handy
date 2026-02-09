# Tasks: Post-Processing Pipeline LLM Swap

**Input**: Design documents from `/specs/012-post-processing-pipeline/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Not requested in spec; no test tasks included.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm current implementation points before changes

- [x] T001 Review post-processing pipeline entry points in src-tauri/src/actions.rs and src-tauri/src/local_llm/qa.rs

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Shared settings foundations required by all stories

- [x] T002 Update provider defaults to include Internal in src-tauri/src/settings.rs
- [x] T003 Seed fixed Cleanup/Q&A/Report prompts (including Cleanup storage) in src-tauri/src/settings.rs

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 1 - Enable Post-Processing Pipeline (Priority: P1) 🎯 MVP

**Goal**: Debug toggle controls post-processing visibility and activation

**Independent Test**: Toggle in Debug settings hides/shows post-processing UI and gates runs

### Implementation for User Story 1

- [x] T004 [US1] Confirm post-processing toggle updates visibility in src/components/settings/PostProcessingToggle.tsx and src/components/Sidebar.tsx
- [x] T005 [P] [US1] Align debug-toggle copy with debug-only behavior in src/components/settings/debug/DebugSettings.tsx and src/i18n/locales/en/translation.json

**Checkpoint**: User Story 1 is independently functional

---

## Phase 4: User Story 2 - Manage Post-Processing Prompts (Priority: P2)

**Goal**: Fixed Cleanup/Q&A/Report prompts are editable and creation is disabled

**Independent Test**: Edit all three prompts, restart, and confirm persistence

### Implementation for User Story 2

- [x] T006 [US2] Replace prompt creation UI with fixed Cleanup/Q&A/Report editors in src/components/settings/post-processing/PostProcessingSettings.tsx
- [x] T007 [P] [US2] Remove Q&A prompt editor from Debug settings in src/components/settings/debug/DebugSettings.tsx
- [x] T008 [US2] Restrict prompt updates to existing Cleanup/Q&A/Report entries in src-tauri/src/shortcut/mod.rs
- [x] T009 [P] [US2] Ensure prompt edits persist via settings store mapping in src/stores/settingsStore.ts

**Checkpoint**: User Story 2 is independently functional

---

## Phase 5: User Story 3 - Choose Processing Provider (Priority: P3)

**Goal**: Internal vs external providers route the LLM engine without changing UI flow

**Independent Test**: Switch provider and verify Cleanup → Q&A Loop → Report runs with selected engine

### Implementation for User Story 3

- [x] T010 [P] [US3] Add Internal provider handling in src/components/settings/PostProcessingSettingsApi/usePostProcessProviderState.ts
- [x] T011 [P] [US3] Update provider selector UI for Internal in src/components/settings/PostProcessingSettingsApi/ProviderSelect.tsx and src/components/settings/post-processing/PostProcessingSettings.tsx
- [x] T012 [US3] Route external providers to remote OpenAI-compatible LLM in src-tauri/src/actions.rs
- [x] T013 [P] [US3] Add remote completion helper for Cleanup/Q&A/Report in src-tauri/src/llm_client.rs
- [x] T014 [US3] Preserve internal pipeline and Q&A loop limit in src-tauri/src/local_llm/qa.rs and src-tauri/src/managers/qa.rs

**Checkpoint**: User Story 3 is independently functional

---

## Phase 6: Polish & Cross-Cutting Concerns

- [x] T015 [P] Validate quickstart steps and update notes in specs/012-post-processing-pipeline/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational completion
- **Polish (Phase 6)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Depends on Foundational; no dependencies on other stories
- **User Story 2 (P2)**: Depends on Foundational; can proceed independently of US1
- **User Story 3 (P3)**: Depends on Foundational; can proceed independently of US1/US2

### Parallel Opportunities

- T005 can run in parallel with T004
- T007 and T009 can run in parallel with T006
- T010, T011, and T013 can run in parallel (separate files)

---

## Parallel Example: User Story 2

```bash
Task: "Replace prompt creation UI with fixed Cleanup/Q&A/Report editors in src/components/settings/post-processing/PostProcessingSettings.tsx"
Task: "Remove Q&A prompt editor from Debug settings in src/components/settings/debug/DebugSettings.tsx"
Task: "Ensure prompt edits persist via settings store mapping in src/stores/settingsStore.ts"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational
3. Complete Phase 3: User Story 1
4. Validate toggle behavior

### Incremental Delivery

1. Setup + Foundational
2. User Story 1 → validate
3. User Story 2 → validate prompt editing
4. User Story 3 → validate provider routing
5. Polish quickstart validation

### Parallel Team Strategy

- Developer A: User Story 1 tasks
- Developer B: User Story 2 tasks
- Developer C: User Story 3 tasks
