# Tasks: BP Notes Onboarding Model Bundle Install

**Input**: Design documents from `/specs/024-model-bundle-onboarding/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: This feature explicitly requires backend and frontend tests; test tasks are included per user story.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create feature scaffolding and shared frontend model/state primitives.

- [ ] T001 Create model bundle manager scaffold in src-tauri/src/managers/model_bundle.rs and export it in src-tauri/src/managers/mod.rs
- [ ] T002 Create model bundle command scaffold in src-tauri/src/commands/model_bundle.rs and export it in src-tauri/src/commands/mod.rs
- [ ] T003 [P] Add onboarding model bundle request/response types in src/lib/types.ts
- [ ] T004 [P] Add onboarding model bundle copy keys in src/i18n/locales/en/translation.json

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Implement shared install-state/event plumbing required by all user stories.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [ ] T005 Implement `ModelBundleInstallAttempt` domain structs and phase enums in src-tauri/src/managers/model_bundle.rs
- [ ] T006 Implement shared progress/error payload builders and correlation-id helpers in src-tauri/src/managers/model_bundle.rs
- [ ] T007 Register model bundle Tauri command and manager wiring in src-tauri/src/lib.rs
- [ ] T008 Regenerate and commit Tauri bindings for new command and payloads in src/bindings.ts
- [ ] T009 Implement onboarding bundle state machine baseline (`idle -> requesting_url -> downloading -> extracting -> validating -> success/error`) in src/stores/onboardingStore.ts

**Checkpoint**: Foundation complete; user stories can now be implemented and tested independently.

---

## Phase 3: User Story 1 - Install model bundle in one flow (Priority: P1) 🎯 MVP

**Goal**: Replace three model downloads with one end-to-end bundle flow that downloads, extracts to app-data root, validates folders, and proceeds.

**Independent Test**: On fresh install with valid key, onboarding performs single bundle download + preparing phase, validates folders, and advances.

### Tests for User Story 1

- [ ] T010 [P] [US1] Add backend extraction happy-path test in src-tauri/tests/onboarding/model_bundle_extract_success.rs
- [ ] T011 [P] [US1] Add backend metadata/download happy-path test with mocked HTTP endpoint in src-tauri/tests/onboarding/model_bundle_download_success.rs
- [ ] T012 [P] [US1] Add frontend onboarding success state-machine test in src/test/onboarding/modelBundleSuccessFlow.test.ts

### Implementation for User Story 1

- [ ] T013 [US1] Implement authenticated metadata lookup and server-authoritative version resolution in src-tauri/src/managers/model_bundle.rs
- [ ] T014 [US1] Implement streaming single-file download with download progress emission in src-tauri/src/managers/model_bundle.rs
- [ ] T015 [US1] Implement safe extraction into app-data root with directory creation in src-tauri/src/managers/model_bundle.rs
- [ ] T016 [US1] Implement folder validation (`models`, `tts_models`, `llm_models`, non-empty checks) in src-tauri/src/managers/model_bundle.rs
- [ ] T017 [US1] Implement post-success zip delete-attempt with non-fatal cleanup handling in src-tauri/src/managers/model_bundle.rs
- [ ] T018 [US1] Expose end-to-end `install_model_bundle` command handler in src-tauri/src/commands/model_bundle.rs
- [ ] T019 [US1] Replace three-download onboarding trigger with single bundle invoke flow in src/components/onboarding/OnboardingFlow.tsx
- [ ] T020 [US1] Implement `Download Models` and `Preparing Models` UI step component in src/components/onboarding/ModelBundleStep.tsx
- [ ] T021 [US1] Wire backend progress events to onboarding UI progress state in src/hooks/useModelBundleInstall.ts

**Checkpoint**: US1 is independently functional and delivers MVP onboarding value.

---

## Phase 4: User Story 2 - Recover from download or preparation errors (Priority: P2)

**Goal**: Provide phase-specific failures and repair actions (retry, re-download, back-to-key for auth).

**Independent Test**: Simulate auth/network/extract failures and verify correct actions, retry limits, and recovery paths.

### Tests for User Story 2

- [ ] T022 [P] [US2] Add backend auth/network/extract/validation failure mapping tests in src-tauri/tests/onboarding/model_bundle_failure_paths.rs
- [ ] T023 [P] [US2] Add backend bounded retry-budget and re-download-restart test in src-tauri/tests/onboarding/model_bundle_retry_budget.rs
- [ ] T024 [P] [US2] Add frontend error-action rendering test (auth vs network vs extract) in src/test/onboarding/modelBundleErrorActions.test.tsx

### Implementation for User Story 2

- [ ] T025 [US2] Implement partial-download cleanup on failed/interrupted download in src-tauri/src/managers/model_bundle.rs
- [ ] T026 [US2] Implement phase-specific error code classification and retryability mapping in src-tauri/src/managers/model_bundle.rs
- [ ] T027 [US2] Enforce bounded retries per phase and explicit re-download restart transition in src/stores/onboardingStore.ts
- [ ] T028 [US2] Implement Retry and Re-download button behavior by phase in src/components/onboarding/ModelBundleStep.tsx
- [ ] T029 [US2] Implement Back-to-Key action for auth failures in src/components/onboarding/ApiKeyStep.tsx

**Checkpoint**: US1 and US2 both work independently with deterministic recovery behavior.

---

## Phase 5: User Story 3 - Diagnose installs with structured signals (Priority: P3)

**Goal**: Emit structured progress/success/error diagnostics with correlation and security safeguards.

**Independent Test**: Run one success and one failure install attempt; verify diagnostic events/logs and sensitive-data exclusions.

### Tests for User Story 3

- [ ] T030 [P] [US3] Add backend ZipSlip rejection test for malicious archive entries in src-tauri/tests/onboarding/model_bundle_zipslip.rs
- [ ] T031 [P] [US3] Add backend diagnostics payload schema test for progress/installed/error events in src-tauri/tests/onboarding/model_bundle_diagnostics.rs
- [ ] T032 [P] [US3] Add frontend event listener payload handling test in src/test/onboarding/modelBundleTelemetryEvents.test.ts

### Implementation for User Story 3

- [ ] T033 [US3] Emit `download-progress` events for `download` and `extract` phases in src-tauri/src/managers/model_bundle.rs
- [ ] T034 [US3] Emit `model-bundle-installed` success event and `model-bundle-error` failure event in src-tauri/src/managers/model_bundle.rs
- [ ] T035 [US3] Add structured phase-boundary logs with API key redaction guarantees in src-tauri/src/managers/model_bundle.rs
- [ ] T036 [US3] Propagate `correlationId` through invoke/result/event handling in src/hooks/useModelBundleInstall.ts
- [ ] T037 [US3] Render phase-aware diagnostic error messaging in onboarding step UI in src/components/onboarding/ModelBundleStep.tsx

**Checkpoint**: All user stories are independently functional and diagnosable.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final documentation and end-to-end validation across stories.

- [ ] T038 [P] Document models bundle format and install locations in README.md
- [ ] T039 Run quickstart validation scenarios and record outcomes in specs/024-model-bundle-onboarding/quickstart.md
- [ ] T040 [P] Run lint/typecheck/targeted tests and capture final verification notes in specs/024-model-bundle-onboarding/plan.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies.
- **Phase 2 (Foundational)**: Depends on Phase 1 and blocks all user stories.
- **Phase 3 (US1)**: Depends on Phase 2; establishes MVP.
- **Phase 4 (US2)**: Depends on Phase 2; can proceed after US1 baseline wiring exists.
- **Phase 5 (US3)**: Depends on Phase 2; can proceed after shared manager/event scaffolding exists.
- **Phase 6 (Polish)**: Depends on completion of desired user stories.

### User Story Dependencies

- **US1 (P1)**: No dependency on other stories after Phase 2.
- **US2 (P2)**: Uses US1 flow components but remains independently testable through failure simulation.
- **US3 (P3)**: Uses shared flow components but remains independently testable via event/log validation.

### Within Each User Story

- Tests should be authored before implementation and should fail initially.
- Backend manager behavior before command/UI wiring.
- Event/state wiring before final UI behavior polish.

---

## Parallel Execution Examples

### User Story 1

- Run in parallel: T010, T011, T012 (different test files)
- Run in parallel: T019 and T021 after T018 is available (different frontend files)

### User Story 2

- Run in parallel: T022, T023, T024 (independent test coverage)
- Run in parallel: T028 and T029 after T027 establishes retry state behavior

### User Story 3

- Run in parallel: T030, T031, T032 (independent security/diagnostics tests)
- Run in parallel: T036 and T037 after T033/T034 event payloads are stable

---

## Implementation Strategy

### MVP First (US1 only)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3 (US1).
3. Validate independent test for US1 on fresh install flow.
4. Demo/deploy MVP if stable.

### Incremental Delivery

1. Deliver US1 single-bundle onboarding.
2. Add US2 deterministic recovery paths.
3. Add US3 diagnostic signal hardening.
4. Finish with Phase 6 documentation and verification.

### Parallel Team Strategy

1. Team collaborates on Setup + Foundational.
2. Then split by story track:
   - Dev A: US1 flow and extraction path
   - Dev B: US2 recovery and retry behavior
   - Dev C: US3 diagnostics and security tests
