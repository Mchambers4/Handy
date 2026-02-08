# Tasks: Embedded Local LLM Hello World

**Input**: Design documents from `/specs/007-embedded-llama-hello/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Include a small unit test for model path validation as requested in deliverables.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [ ] T001 Add vendored llama.cpp source at pinned commit under third_party/llama.cpp and record commit hash in third_party/llama.cpp/README.md

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

- [ ] T002 Add cmake build integration for llama.cpp in src-tauri/build.rs and build-dependencies in src-tauri/Cargo.toml
- [ ] T003 [P] Create local LLM module scaffolding in src-tauri/src/local_llm/mod.rs with public interface stubs
- [ ] T004 [P] Add hello-world settings defaults and fields in src-tauri/src/settings.rs and src-tauri/resources/default_settings.json
- [ ] T005 [P] Add hello-world settings wiring in src/bindings.ts and src/stores/settingsStore.ts for local_llm_hello_* fields

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Run Embedded Hello World (Priority: P1)

**Goal**: Provide a dev-only button to run embedded llama.cpp and display the output.

**Independent Test**: Configure a valid model path and press the Debug Settings button to see output text.

### Implementation for User Story 1

- [ ] T006 [P] [US1] Implement LocalLlmRunner and run_local_llm_hello in src-tauri/src/local_llm/runner.rs and src-tauri/src/local_llm/mod.rs
- [ ] T007 [P] [US1] Add Tauri command in src-tauri/src/commands/local_llm.rs and register it in src-tauri/src/commands/mod.rs and src-tauri/src/lib.rs
- [ ] T008 [P] [US1] Add command bindings in src/bindings.ts and update types in src/lib/types.ts for run_local_llm_hello response
- [ ] T009 [P] [US1] Create Debug Settings UI component in src/components/settings/debug/LocalLlmHello.tsx with button, output display, and status
- [ ] T010 [US1] Wire LocalLlmHello into src/components/settings/debug/DebugSettings.tsx and add a model path input field
- [ ] T011 [P] [US1] Add i18n strings for debug UI in src/i18n/locales/en/translation.json and mirror keys in other locale files

**Checkpoint**: User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - Handle Missing or Invalid Model (Priority: P2)

**Goal**: Return clear errors and keep the app stable when the model path is invalid.

**Independent Test**: Set an invalid model path and invoke the button to see the error message.

### Tests for User Story 2

- [ ] T012 [P] [US2] Add unit test for model path validation in src-tauri/src/local_llm/tests.rs

### Implementation for User Story 2

- [ ] T013 [US2] Add model path validation and clear error strings in src-tauri/src/local_llm/runner.rs
- [ ] T014 [US2] Surface error messages in the Debug Settings UI in src/components/settings/debug/LocalLlmHello.tsx
- [ ] T015 [P] [US2] Log model path, load status, token count, and elapsed time via tauri-plugin-log in src-tauri/src/local_llm/runner.rs

**Checkpoint**: User Story 2 should be fully functional and testable independently

---

## Phase 5: User Story 3 - Follow Simple Setup Guidance (Priority: P3)

**Goal**: Provide clear setup documentation to run the hello-world action.

**Independent Test**: Follow the docs from a clean repo and produce a completion.

### Implementation for User Story 3

- [ ] T016 [US3] Add documentation page in docs/local-llm-hello-world.md covering model placement, running the action, and rebuild steps
- [ ] T017 [US3] Link the new documentation from README.md (or BUILD.md if preferred)

**Checkpoint**: User Story 3 should be fully functional and testable independently

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T018 [P] Review and align specs/007-embedded-llama-hello/quickstart.md with final UI labels and settings names
- [ ] T019 [P] Add brief developer notes in third_party/llama.cpp/README.md about Windows build assumptions (/MD)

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

- T006 Implement LocalLlmRunner in src-tauri/src/local_llm/runner.rs
- T009 Create Debug Settings UI in src/components/settings/debug/LocalLlmHello.tsx
- T011 Add i18n strings in src/i18n/locales/en/translation.json

### User Story 2

- T012 Add unit test in src-tauri/src/local_llm/tests.rs
- T015 Add logging in src-tauri/src/local_llm/runner.rs

### User Story 3

- T016 Add docs/local-llm-hello-world.md
- T017 Link docs in README.md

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
