# Tasks: Local TTS Question Playback

**Input**: Design documents from `/specs/018-piper-tts-playback/`
**Prerequisites**: plan.md (required), spec.md (required), research.md, data-model.md, contracts/, quickstart.md

**Tests**: Include tests because the specification explicitly requires automated smoke validation and non-regression behavior checks.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create feature scaffolding and entry points

- [x] T001 Create TTS manager module scaffold in src-tauri/src/managers/tts.rs
- [x] T002 Register TTS manager module export in src-tauri/src/managers/mod.rs
- [x] T003 Create TTS command module scaffold in src-tauri/src/commands/tts.rs
- [x] T004 Register TTS command module export in src-tauri/src/commands/mod.rs
- [x] T005 [P] Create frontend TTS selector component scaffolds in src/components/tts-model-selector/TtsModelSelector.tsx and src/components/tts-model-selector/TtsModelDropdown.tsx
- [x] T006 [P] Create frontend TTS state scaffolds in src/stores/ttsStore.ts and src/hooks/useTtsModels.ts

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Implement shared backend/frontend plumbing that all user stories depend on

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T007 Add TTS settings fields and defaults in src-tauri/src/settings.rs
- [x] T008 Regenerate and validate settings bindings for new TTS fields in src/bindings.ts
- [x] T009 Wire `TtsManager` into app state initialization in src-tauri/src/lib.rs
- [x] T010 Register TTS commands in Tauri invoke handler in src-tauri/src/lib.rs
- [x] T011 Implement TTS model catalog data structure and app-data model directory resolution in src-tauri/src/managers/tts.rs
- [x] T012 Implement shared TTS event payload types and emit helpers in src-tauri/src/managers/tts.rs
- [x] T013 [P] Implement Piper subprocess launcher with Windows hidden-console flags in src-tauri/src/managers/tts.rs
- [x] T014 [P] Implement temp WAV lifecycle helpers (create/play/delete) in src-tauri/src/managers/tts.rs
- [x] T015 [P] Add shared frontend TTS event listeners and typed state transitions in src/stores/ttsStore.ts

**Checkpoint**: Foundation ready; user stories can start

---

## Phase 3: User Story 1 - Enable and select a local voice (Priority: P1) 🎯 MVP

**Goal**: Officers can view, download, and select TTS voice models with persistent settings

**Independent Test**: From footer selector, download/select a voice and confirm persistence after restart with `tts_enabled` still defaulting to false.

### Tests for User Story 1

- [x] T016 [P] [US1] Add command-level tests for list/select/get settings behavior in src-tauri/src/commands/tts_tests.rs
- [x] T017 [P] [US1] Add manager tests for model download status/progress transitions in src-tauri/src/managers/tts_tests.rs
- [x] T018 [P] [US1] Add frontend store test for TTS model event handling in src/stores/__tests__/ttsStore.test.ts

### Implementation for User Story 1

- [x] T019 [US1] Implement `list_tts_models` and `get_tts_settings` commands in src-tauri/src/commands/tts.rs
- [x] T020 [US1] Implement `download_tts_model` command and progress event emission in src-tauri/src/commands/tts.rs and src-tauri/src/managers/tts.rs
- [x] T021 [US1] Implement `select_tts_model` and `update_tts_settings` commands with persistence in src-tauri/src/commands/tts.rs and src-tauri/src/settings.rs
- [x] T022 [US1] Implement trust/governance validation parity with existing STT/LLM model policy in src-tauri/src/managers/tts.rs
- [x] T023 [US1] Implement TTS selector button/dropdown UI in src/components/tts-model-selector/TtsModelSelector.tsx and src/components/tts-model-selector/TtsModelDropdown.tsx
- [x] T024 [US1] Integrate TTS selector into footer model area in src/components/footer/Footer.tsx
- [x] T025 [US1] Add i18n keys for TTS selector states in src/i18n/locales/en/translation.json and src/i18n/locales/es/translation.json and src/i18n/locales/fr/translation.json and src/i18n/locales/vi/translation.json
- [x] T026 [US1] Regenerate command bindings for new TTS commands in src/bindings.ts

**Checkpoint**: User Story 1 is independently functional and testable

---

## Phase 4: User Story 2 - Hear current question on hotkey entry (Priority: P1)

**Goal**: Current Q&A question is spoken once when Q&A is entered via hotkey

**Independent Test**: Enter Q&A via hotkey and verify one immediate playback without visual UI behavior changes.

### Tests for User Story 2

- [x] T027 [P] [US2] Add integration test for hotkey session current-question speak trigger in src-tauri/src/managers/qa_tests.rs
- [x] T028 [P] [US2] Add automated Piper smoke test for WAV generation and cleanup in src-tauri/src/managers/tts_tests.rs

### Implementation for User Story 2

- [x] T029 [US2] Add session audio mode state model (`hotkey_enabled` vs `ui_disabled`) in src-tauri/src/managers/qa.rs
- [x] T030 [US2] Set session audio mode on quick-hotkey activation path in src-tauri/src/shortcut/handler.rs and src-tauri/src/actions.rs
- [x] T031 [US2] Trigger `TtsManager.speak` for active question on hotkey Q&A entry with eligibility gating in src-tauri/src/actions.rs
- [x] T032 [US2] Emit speaking lifecycle and error events (`tts-speaking-started`, `tts-speaking-finished`, `tts-error`) in src-tauri/src/managers/tts.rs

**Checkpoint**: User Story 2 is independently functional and testable

---

## Phase 5: User Story 3 - Continue playback only in hotkey audio mode (Priority: P2)

**Goal**: Next questions are spoken after answers only in hotkey-started sessions; UI click sessions never auto-play

**Independent Test**: In a hotkey-started session, answer and hear next question; in a UI-click session, no autoplay for current or next question.

### Tests for User Story 3

- [x] T033 [P] [US3] Add integration test for post-answer next-question playback sequencing in src-tauri/src/managers/qa_tests.rs
- [x] T034 [P] [US3] Add integration test for UI-click isolation and immutable session mode in src-tauri/src/managers/qa_tests.rs

### Implementation for User Story 3

- [x] T035 [US3] Enforce immutable session audio mode for lifetime of Q&A thread in src-tauri/src/managers/qa.rs and src-tauri/src/actions.rs
- [x] T036 [US3] Implement queued playback policy (finish current audio before next-question playback) in src-tauri/src/managers/tts.rs
- [x] T037 [US3] Trigger next-question playback only after answer submission transition in src-tauri/src/actions.rs
- [x] T038 [US3] Ensure UI-click Q&A entry path sets audio mode disabled and blocks autoplay in src-tauri/src/commands/qa.rs and src-tauri/src/actions.rs

**Checkpoint**: User Story 3 is independently functional and testable

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final validation, regression checks, and documentation alignment

- [x] T039 [P] Run and document quickstart validation results in specs/018-piper-tts-playback/quickstart.md
- [x] T040 [P] Add regression tests for STT/LLM selector non-regression in src/components/model-selector/__tests__/ModelSelector.test.tsx and src/components/llm-model-selector/__tests__/LlmModelSelector.test.tsx
- [x] T041 Verify offline-first and non-blocking failure behavior across stories in src-tauri/src/managers/tts_tests.rs
- [x] T042 Update feature notes and release checklist entries in specs/018-piper-tts-playback/spec.md
- [x] T043 [P] Add UI non-regression test proving no Q&A visual flow/state changes during playback in src/components/inbox/__tests__/InboxView.tts-nonvisual.test.tsx
- [x] T044 Add cold-start latency benchmark task for SC-001 (<1.5s) in src-tauri/src/managers/tts_tests.rs
- [x] T045 Add warm-start latency benchmark task for SC-002 (<500ms) in src-tauri/src/managers/tts_tests.rs

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies
- **Foundational (Phase 2)**: Depends on Setup and blocks all stories
- **User Story Phases (3-5)**: Depend on Foundational completion
- **Polish (Phase 6)**: Depends on completed user stories

### User Story Dependencies

- **US1 (P1)**: Starts after Foundational; no dependency on US2/US3
- **US2 (P1)**: Starts after Foundational; independent of US1 for backend trigger flow
- **US3 (P2)**: Starts after Foundational and builds on playback behavior delivered in US2

### Story Completion Order

- Preferred delivery: **US1 -> US2 -> US3**
- Parallel option after Foundational: **US1 and US2 concurrently**, then **US3**

---

## Parallel Execution Examples

### User Story 1

- T016 [US1] command tests in src-tauri/src/commands/tts_tests.rs
- T017 [US1] manager tests in src-tauri/src/managers/tts_tests.rs
- T018 [US1] frontend store test in src/stores/__tests__/ttsStore.test.ts

### User Story 2

- T027 [US2] hotkey integration test in src-tauri/src/managers/qa_tests.rs
- T028 [US2] Piper smoke test in src-tauri/src/managers/tts_tests.rs

### User Story 3

- T033 [US3] next-question sequencing test in src-tauri/src/managers/qa_tests.rs
- T034 [US3] UI-click isolation test in src-tauri/src/managers/qa_tests.rs

---

## Implementation Strategy

### MVP First (US1 only)

1. Complete Phase 1 and Phase 2
2. Deliver Phase 3 (US1)
3. Validate US1 independently (download/select/persist)
4. Demo MVP

### Incremental Delivery

1. Foundation ready (Phases 1-2)
2. Deliver US1 (model management)
3. Deliver US2 (hotkey current-question playback)
4. Deliver US3 (sequential and isolation behavior)
5. Execute Polish phase

### Parallel Team Strategy

1. Team aligns on Phases 1-2 together
2. Split work after foundation:
   - Dev A: US1 frontend + command wiring
   - Dev B: US2 session trigger + speak lifecycle
   - Dev C: US3 sequencing + isolation
3. Merge on shared `actions.rs` changes with sequencing safeguards

---

## Notes

- `[P]` tasks are safe for parallel execution (different files or non-conflicting test paths)
- User story tasks include `[US#]` labels for traceability
- Keep each story independently testable at checkpoint before continuing
- Ensure smoke test supports local real Piper and CI mock modes per spec
