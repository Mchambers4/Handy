# Tasks: External Azure TTS Provider Settings

**Input**: Design documents from `/specs/020-azure-external-tts/`
**Prerequisites**: `plan.md` (required), `spec.md` (required for user stories), `research.md`, `data-model.md`, `contracts/`

**Tests**: Include targeted frontend/backend tests because quickstart defines explicit validation and regression procedures.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare shared typing, localization, and feature scaffolding.

- [x] T001 Add external TTS feature task references in specs/020-azure-external-tts/quickstart.md
- [x] T002 Define frontend provider-mode and external-settings types in src/lib/types.ts
- [x] T003 [P] Add debug TTS provider translation keys in src/i18n/locales/en/translation.json
- [x] T004 [P] Add debug TTS provider translation keys in src/i18n/locales/es/translation.json
- [x] T005 [P] Add debug TTS provider translation keys in src/i18n/locales/fr/translation.json
- [x] T006 [P] Add debug TTS provider translation keys in src/i18n/locales/vi/translation.json

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Build shared backend/frontend plumbing required by all user stories.

**⚠️ CRITICAL**: No user story implementation starts before this phase completes.

- [x] T007 Add provider mode and external endpoint fields to app settings model in src-tauri/src/settings.rs
- [x] T008 Add secure token API key storage helpers and masked-read helpers in src-tauri/src/commands/tts.rs
- [x] T009 Add TTS provider settings commands (`get_tts_provider_settings`, `update_tts_provider_settings`) in src-tauri/src/commands/tts.rs
- [x] T010 Register new TTS provider commands in src-tauri/src/lib.rs
- [x] T011 Add provider mode and external settings bindings to generated command types in src/bindings.ts
- [x] T012 Add shared provider settings client helper for command calls in src/hooks/useSettings.ts
- [x] T013 Add `TtsPlaybackRequest` runtime state struct and status enum in src-tauri/src/managers/tts.rs
- [x] T014 Add in-memory external token cache struct and expiry-check utility in src-tauri/src/managers/tts.rs
- [x] T015 Add cancellable playback request tracking primitives in src-tauri/src/managers/tts.rs

**Checkpoint**: Foundation is ready; user stories can now be implemented.

---

## Phase 3: User Story 1 - Select TTS Provider in Debug Settings (Priority: P1) 🎯 MVP

**Goal**: Let debug users switch between internal and external TTS provider modes with persistence.

**Independent Test**: In Debug settings, toggling internal/external updates active mode immediately and survives restart.

### Tests for User Story 1

- [x] T016 [P] [US1] Add debug settings provider toggle render/interaction tests in src/components/settings/debug/DebugSettings.test.tsx
- [x] T017 [P] [US1] Add settings persistence tests for provider mode in src/test/settings-provider-mode.test.tsx

### Implementation for User Story 1

- [x] T018 [US1] Create TTS provider mode selector component in src/components/settings/debug/TtsProviderModeSelector.tsx
- [x] T019 [US1] Integrate provider selector into debug settings screen in src/components/settings/debug/DebugSettings.tsx
- [x] T020 [US1] Wire provider selector state and update handlers in src/hooks/useSettings.ts
- [x] T021 [US1] Persist selected provider mode through backend settings update path in src-tauri/src/commands/tts.rs
- [x] T022 [US1] Ensure provider mode is loaded into frontend settings state on startup in src/hooks/useSettings.ts

**Checkpoint**: US1 is independently functional and testable (provider switch + persistence).

---

## Phase 4: User Story 2 - Configure External TTS Connection Values (Priority: P2)

**Goal**: Show and edit external token/TTS configuration only when external mode is active, with secure API-key handling.

**Independent Test**: Internal mode hides external fields; external mode shows editable fields; endpoint values persist; API key is masked and securely stored.

### Tests for User Story 2

- [x] T023 [P] [US2] Add conditional visibility tests for external fields in src/components/settings/debug/DebugSettings.test.tsx
- [x] T024 [P] [US2] Add secure token API key persistence/masking tests in src-tauri/src/commands/tts.rs
- [x] T025 [P] [US2] Add URL validation tests for external endpoint settings in src-tauri/src/commands/tts.rs

### Implementation for User Story 2

- [x] T026 [US2] Create external endpoint settings form component in src/components/settings/debug/ExternalTtsSettingsForm.tsx
- [x] T027 [US2] Render external settings form conditionally in debug settings when mode is external in src/components/settings/debug/DebugSettings.tsx
- [x] T028 [US2] Implement frontend validation messaging for missing/malformed endpoint fields in src/components/settings/debug/ExternalTtsSettingsForm.tsx
- [x] T029 [US2] Persist token endpoint and TTS endpoint fields in app settings model in src-tauri/src/settings.rs
- [x] T030 [US2] Save token API key to secure secret storage and return masked value in provider settings command in src-tauri/src/commands/tts.rs
- [x] T031 [US2] Block external playback preflight when external config is incomplete/invalid in src-tauri/src/managers/tts.rs

**Checkpoint**: US2 is independently functional and testable (conditional fields + secure config behavior).

---

## Phase 5: User Story 3 - Play Questions Through External TTS (Priority: P3)

**Goal**: Use external token + synthesis flow for question playback while reusing existing playback path and preserving explicit failure/cancellation semantics.

**Independent Test**: In external mode with valid endpoints, question playback produces audio; internal mode remains unchanged; failures are actionable with no fallback; provider switch cancels in-flight request.

### Tests for User Story 3

- [x] T032 [P] [US3] Add token lifecycle tests (reuse until near expiry, refresh on expiry) in src-tauri/src/managers/tts_tests.rs
- [x] T033 [P] [US3] Add external synthesis response normalization tests (stream and file payload) in src-tauri/src/managers/tts_tests.rs
- [x] T034 [P] [US3] Add no-fallback-on-external-failure test coverage in src-tauri/src/managers/tts_tests.rs
- [x] T035 [P] [US3] Add provider-switch cancellation behavior tests in src-tauri/src/managers/tts_tests.rs

### Implementation for User Story 3

- [x] T036 [US3] Add external token fetch client using `x-api-key` header in src-tauri/src/managers/tts.rs
- [x] T037 [US3] Implement in-memory token cache reuse/refresh logic in src-tauri/src/managers/tts.rs
- [x] T038 [US3] Add external synthesis request flow with bearer token authorization in src-tauri/src/managers/tts.rs
- [x] T039 [US3] Normalize external stream/file responses into WAV playback input in src-tauri/src/managers/tts.rs
- [x] T040 [US3] Route external synthesis output through existing `play_audio_file` playback path in src-tauri/src/managers/tts.rs
- [x] T041 [US3] Keep internal provider behavior unchanged inside `speak()` branch selection in src-tauri/src/managers/tts.rs
- [x] T042 [US3] Implement actionable external token/synthesis error mapping and `tts-error` emission in src-tauri/src/managers/tts.rs
- [x] T043 [US3] Enforce no automatic internal fallback when external request fails in src-tauri/src/managers/tts.rs
- [x] T044 [US3] Cancel in-flight playback request on provider switch and emit `tts-playback-canceled` in src-tauri/src/managers/tts.rs
- [x] T045 [US3] Preserve QA question playback entry points while using provider-aware `tts_manager.speak()` in src-tauri/src/actions.rs

**Checkpoint**: US3 is independently functional and testable (external playback end-to-end with explicit failure/cancel semantics).

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final quality, documentation, and regression validation across stories.

- [x] T046 [P] Align generated command contract docs with implementation updates in specs/020-azure-external-tts/contracts/external-tts-provider.openapi.yaml
- [x] T047 [P] Update data model transitions/status notes to match final implementation in specs/020-azure-external-tts/data-model.md
- [x] T048 [P] Update quickstart verification steps/results with final command names in specs/020-azure-external-tts/quickstart.md
- [x] T049 Run frontend regression suite for debug settings and provider mode UI in src/components/settings/debug/
- [ ] T050 Run backend regression suite for external/internal TTS manager behavior in src-tauri/src/managers/tts_tests.rs
- [x] T051 Record SC-001..SC-005 evidence notes in specs/020-azure-external-tts/research.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: Starts immediately.
- **Phase 2 (Foundational)**: Depends on Phase 1; blocks all user stories.
- **Phase 3 (US1)**: Depends on Phase 2 completion.
- **Phase 4 (US2)**: Depends on Phase 2 and uses US1 mode selector UX.
- **Phase 5 (US3)**: Depends on Phase 2 and external settings from US2.
- **Phase 6 (Polish)**: Depends on all targeted user stories being complete.

### User Story Dependencies

- **US1 (P1)**: No dependency on other stories after foundational phase.
- **US2 (P2)**: Depends on US1 provider selection UI but remains independently testable.
- **US3 (P3)**: Depends on US2 external configuration fields; remains independently testable through QA playback flow.

### Contract & Data-Model Mapping

- Contract `/tts/provider` GET/PATCH → T009, T010, T011, T020, T021, T029, T030.
- Contract `/tts/questions/speak` POST → T036, T038, T039, T040, T042, T043, T045.
- Contract events `tts-speaking-started`, `tts-speaking-finished`, `tts-error`, `tts-playback-canceled` → T040, T042, T044.
- Data model `TtsProviderMode` + `ExternalTtsSettings` → T007, T018, T026, T029, T030.
- Data model `ExternalTokenSession` → T014, T032, T036, T037.
- Data model `TtsPlaybackRequest` + `ExternalSynthesisPayload` → T013, T015, T033, T038, T039, T044.

---

## Parallel Execution Examples

### User Story 1

```bash
# Parallelizable US1 tests
T016, T017
```

### User Story 2

```bash
# Parallelizable US2 tests
T023, T024, T025
```

### User Story 3

```bash
# Parallelizable US3 tests
T032, T033, T034, T035
```

---

## Implementation Strategy

### MVP First (US1)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3 (US1) and validate provider switching/persistence.
3. Demo MVP with debug-surface provider control.

### Incremental Delivery

1. Add US2 for conditional external configuration and secure secret handling.
2. Add US3 for external token+synthesis playback path and cancellation semantics.
3. Finish with Phase 6 polish/regression and measurable outcome capture.

### Parallel Team Strategy

1. Developer A: Frontend debug settings and i18n tasks (T018–T028).
2. Developer B: Backend settings/command plumbing (T007–T015, T029–T031).
3. Developer C: External synthesis pipeline and tests (T032–T045).
