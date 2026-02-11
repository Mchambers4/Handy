# Tasks: LLM Model Dropdown

**Input**: Design documents from `/specs/011-llm-model-dropdown/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

## Phase 1: Setup (Shared Infrastructure)

- [x] T001 Create LLM model manager module scaffold in src-tauri/src/managers/llm_models.rs
- [x] T002 Register LLM model manager module in src-tauri/src/managers/mod.rs and App state initialization in src-tauri/src/lib.rs
- [x] T003 Add selected LLM model setting field and defaults in src-tauri/src/settings.rs

---

## Phase 2: Foundational (Blocking Prerequisites)

- [x] T004 Implement LLM model catalog and storage directory handling in src-tauri/src/managers/llm_models.rs
- [x] T005 Implement LLM model download helpers (start, resume, delete files) in src-tauri/src/managers/llm_models.rs
- [x] T006 Implement Tauri commands for LLM models in src-tauri/src/commands/llm_models.rs and wire in src-tauri/src/lib.rs
- [x] T007 Update frontend bindings for new LLM commands/events in src/bindings.ts

---

## Phase 3: User Story 1 - Download and Select an LLM Model (Priority: P1) 🎯 MVP

**Goal**: Provide a debug-only LLM model dropdown that can download and select an LLM model, persist selection, and force pipeline usage.

**Independent Test**: Open the LLM dropdown, download a model, select it, and confirm the pipeline uses the selected model after a restart.

### Implementation

- [x] T008 [P] [US1] Build LLM dropdown UI components in src/components/llm-model-selector/LlmModelSelector.tsx and src/components/llm-model-selector/LlmModelDropdown.tsx
- [x] T009 [US1] Add LLM selector to the footer (debug-only) in src/components/footer/Footer.tsx
- [x] T010 [P] [US1] Add LLM model hook/state management in src/hooks/useLlmModels.ts
- [x] T011 [US1] Persist selected LLM model via command handlers in src-tauri/src/commands/llm_models.rs
- [x] T012 [US1] Use selected LLM model in pipeline and remove settings-based path selection in src-tauri/src/managers/llm.rs
- [x] T013 [US1] Auto-download default LLM model when none exist on pipeline start in src-tauri/src/managers/llm.rs and src-tauri/src/managers/llm_models.rs

---

## Phase 4: User Story 2 - Manage Downloaded LLM Models (Priority: P2)

**Goal**: Allow users to delete downloaded LLM models and auto-select a fallback model if the active one is removed.

**Independent Test**: Delete a non-active LLM model and confirm it is removed; delete the active model and confirm a downloaded model is auto-selected.

### Implementation

- [x] T014 [US2] Delete LLM models and handle active selection fallback in src-tauri/src/managers/llm_models.rs
- [x] T015 [P] [US2] Add delete actions to the LLM dropdown UI in src/components/llm-model-selector/LlmModelDropdown.tsx
- [x] T016 [US2] Emit selection change when auto-selecting fallback model in src-tauri/src/managers/llm_models.rs

---

## Phase 5: User Story 3 - See Status and Errors During LLM Model Downloads (Priority: P3)

**Goal**: Surface LLM download progress and error states in the dropdown.

**Independent Test**: Start a model download and confirm progress updates and error states are visible in the dropdown.

### Implementation

- [x] T017 [US3] Emit download progress and completion events for LLM models in src-tauri/src/managers/llm_models.rs
- [x] T018 [P] [US3] Subscribe to LLM download events and show progress/errors in src/components/llm-model-selector/LlmModelSelector.tsx

---

## Phase 6: Polish & Cross-Cutting Concerns

- [ ] T019 [P] Validate quickstart steps in specs/011-llm-model-dropdown/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies
- **Foundational (Phase 2)**: Depends on Setup
- **User Stories (Phase 3+)**: Depend on Foundational
- **Polish (Phase 6)**: Depends on all user stories

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational
- **User Story 2 (P2)**: Can start after Foundational
- **User Story 3 (P3)**: Can start after Foundational

### Parallel Execution Examples

**User Story 1**:

- T008 (LLM dropdown UI components) and T010 (LLM model hook/state) can run in parallel.

**User Story 2**:

- T014 (backend delete + fallback) and T015 (UI delete action) can run in parallel.

**User Story 3**:

- T017 (emit events) and T018 (subscribe/show progress) can run in parallel.

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Setup and Foundational phases.
2. Complete User Story 1 tasks (T008-T013).
3. Validate User Story 1 independently.

### Incremental Delivery

1. Deliver User Story 1 (download/select + pipeline usage).
2. Deliver User Story 2 (delete + fallback selection).
3. Deliver User Story 3 (download progress/errors).
4. Finish with Polish tasks.
