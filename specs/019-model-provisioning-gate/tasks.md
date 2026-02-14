# Tasks: First-Run Model Provisioning Gate

**Input**: Design documents from `/specs/019-model-provisioning-gate/`
**Prerequisites**: `plan.md` (required), `spec.md` (required for user stories), `research.md`, `data-model.md`, `contracts/`

**Tests**: Include targeted tests because validation scenarios are explicitly requested in the specification and quickstart.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare feature scaffolding, shared types, and localization slots.

- [x] T001 Create provisioning docs index updates in specs/019-model-provisioning-gate/quickstart.md
- [x] T002 Create boot provisioning type definitions in src/lib/types.ts
- [x] T003 [P] Add provisioning i18n keys in src/i18n/locales/en/translation.json
- [x] T004 [P] Add provisioning i18n keys in src/i18n/locales/es/translation.json
- [x] T005 [P] Add provisioning i18n keys in src/i18n/locales/fr/translation.json
- [x] T006 [P] Add provisioning i18n keys in src/i18n/locales/vi/translation.json

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Build core backend orchestration and command/event interfaces required by all stories.

**⚠️ CRITICAL**: No user story implementation starts before this phase completes.

- [x] T007 Define default manifest and category metadata in src-tauri/src/managers/model_boot_defaults.rs
- [x] T008 Define provisioning domain structs/enums in src-tauri/src/managers/model_boot_types.rs
- [x] T009 Implement install registry persistence in src-tauri/src/managers/model_boot_registry.rs
- [x] T010 Implement boot provisioning orchestrator skeleton in src-tauri/src/managers/model_boot.rs
- [x] T011 [P] Add STT readiness/probe helper methods in src-tauri/src/managers/model.rs
- [x] T012 [P] Add LLM readiness/probe helper methods in src-tauri/src/managers/llm_models.rs
- [x] T013 [P] Add TTS readiness/probe helper methods in src-tauri/src/managers/tts.rs
- [x] T014 Implement aggregate event emission `model-provisioning-state-changed` in src-tauri/src/managers/model_boot.rs
- [x] T015 Implement model boot commands (`model_boot_status`, `start_model_provisioning`, `get_model_provisioning_state`) in src-tauri/src/commands/model_boot.rs
- [x] T016 Register model boot commands module export in src-tauri/src/commands/mod.rs
- [x] T017 Register model boot commands in specta collect_commands block in src-tauri/src/lib.rs
- [x] T018 Manage boot provisioning state/manager initialization in src-tauri/src/lib.rs
- [x] T019 Add generated command bindings for model boot APIs in src/bindings.ts

**Checkpoint**: Backend provisioning foundation is ready; story work can proceed.

---

## Phase 3: User Story 1 - Complete First-Run Setup (Priority: P1) 🎯 MVP

**Goal**: Block main app on startup until STT/LLM/TTS defaults are ready, then auto-enter app.

**Independent Test**: Fresh install with no models shows blocking provisioning screen and transitions only after all categories become Ready.

### Tests for User Story 1

- [x] T020 [P] [US1] Add Rust unit tests for boot readiness detection in src-tauri/src/managers/model_boot_tests.rs
- [x] T021 [P] [US1] Add Rust unit tests for no-forced-upgrade policy in src-tauri/src/managers/model_boot_tests.rs
- [x] T022 [P] [US1] Add frontend boot-gate render tests for checking/provisioning/ready in src/test/boot-gate.test.tsx

### Implementation for User Story 1

- [x] T023 [US1] Create BootGate container component in src/components/onboarding/BootGate.tsx
- [x] T024 [P] [US1] Create provisioning status row component in src/components/onboarding/ProvisioningStatusRow.tsx
- [x] T025 [P] [US1] Create provisioning progress summary component in src/components/onboarding/ProvisioningProgress.tsx
- [x] T026 [US1] Add boot-state orchestration hook with command/event wiring in src/hooks/useModelBootProvisioning.ts
- [x] T027 [US1] Integrate BootGate into startup flow and block main UI in src/App.tsx
- [x] T028 [US1] Wire backend command invocations and typed payload mapping in src/lib/modelBootClient.ts
- [x] T029 [US1] Implement provisioning start/check logic and idempotence in src-tauri/src/managers/model_boot.rs
- [x] T030 [US1] Implement startup readiness check entrypoint in src-tauri/src/commands/model_boot.rs

**Checkpoint**: US1 is fully functional and testable as an MVP.

---

## Phase 4: User Story 2 - Recover from Missing or Broken Models (Priority: P2)

**Goal**: Re-run provisioning on startup when any category is missing/invalid and repair only affected categories.

**Independent Test**: Delete one category’s installed files and restart; provisioning reappears and repairs only missing/invalid category.

### Tests for User Story 2

- [x] T031 [P] [US2] Add Rust tests for missing-category re-entry behavior in src-tauri/src/managers/model_boot_tests.rs
- [x] T032 [P] [US2] Add Rust tests for corrupted-artifact invalidation in src-tauri/src/managers/model_boot_tests.rs
- [x] T033 [P] [US2] Add frontend test for selective repair state rendering in src/test/boot-gate-repair.test.tsx

### Implementation for User Story 2

- [x] T034 [US2] Implement missing/invalid category detection against registry and filesystem in src-tauri/src/managers/model_boot.rs
- [x] T035 [US2] Implement per-category selective provisioning (skip already Ready) in src-tauri/src/managers/model_boot.rs
- [x] T036 [US2] Implement atomic temp-to-final install promotion for orchestrated paths in src-tauri/src/managers/model_boot.rs
- [x] T037 [US2] Persist category install verification metadata updates in src-tauri/src/managers/model_boot_registry.rs
- [x] T038 [US2] Add runtime not-ready detection event and restart prompt trigger in src-tauri/src/managers/model_boot.rs
- [x] T039 [US2] Surface runtime restart-repair prompt in UI state handling in src/App.tsx

**Checkpoint**: US1 + US2 function independently; self-healing startup path works.

---

## Phase 5: User Story 3 - Understand and Retry Failures (Priority: P3)

**Goal**: Expose clear failure states, details, and retry without reinstall.

**Independent Test**: Simulated offline/disk failure yields Failed state, details view, and successful retry after conditions recover.

### Tests for User Story 3

- [x] T040 [P] [US3] Add Rust tests for failure-to-retry transition logic in src-tauri/src/managers/model_boot_tests.rs
- [x] T041 [P] [US3] Add frontend tests for failure details and retry CTA in src/test/boot-gate-failure.test.tsx

### Implementation for User Story 3

- [x] T042 [US3] Implement category failure mapping/error payload shaping in src-tauri/src/managers/model_boot.rs
- [x] T043 [US3] Implement retry command path for failed categories in src-tauri/src/commands/model_boot.rs
- [x] T044 [US3] Add details disclosure UI with diagnostics location in src/components/onboarding/BootGate.tsx
- [x] T045 [US3] Add retry action UX and disabled/loading states in src/components/onboarding/BootGate.tsx
- [x] T046 [US3] Emit and consume complete error state transitions in src/hooks/useModelBootProvisioning.ts

**Checkpoint**: All stories are functional, including failure transparency and retry.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Finalize quality, regressions, and documentation.

- [x] T047 [P] Ensure production debug-only dropdown behavior remains unchanged in src/components/footer/Footer.tsx
- [x] T048 [P] Add/refresh selector visibility regression tests in src/components/llm-model-selector/__tests__/LlmModelSelector.test.tsx
- [x] T049 [P] Add/refresh selector visibility regression tests in src/components/tts-model-selector/__tests__/TtsModelSelector.test.tsx
- [x] T050 Run backend regression suite for provisioning changes in src-tauri/src/managers/model_boot_tests.rs
- [x] T051 Run frontend regression suite for boot gate and footer behavior in src/test/
- [x] T052 Update feature quickstart verification notes in specs/019-model-provisioning-gate/quickstart.md
- [x] T053 Define repeatable startup/provisioning measurement procedure for SC-001..SC-005 in specs/019-model-provisioning-gate/quickstart.md
- [x] T054 [P] Add backend scenario measurement script for readiness/provisioning outcomes in scripts/ci/provisioning-metrics.ps1
- [x] T055 [P] Add frontend outcome matrix test for failure/details/retry measurements in src/test/boot-gate-metrics.test.tsx
- [x] T056 Record measured outcomes for SC-001..SC-005 in specs/019-model-provisioning-gate/research.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: Starts immediately.
- **Phase 2 (Foundational)**: Depends on Phase 1; blocks all user stories.
- **Phase 3 (US1)**: Depends on Phase 2 completion.
- **Phase 4 (US2)**: Depends on Phase 2; can start after US1 baseline boot wiring exists.
- **Phase 5 (US3)**: Depends on Phase 2 and US1 boot UI/event pipeline.
- **Phase 6 (Polish)**: Depends on completion of desired user stories.

### User Story Dependencies

- **US1 (P1)**: No dependency on other stories after foundational phase.
- **US2 (P2)**: Depends on US1 boot gate surfaces but remains independently testable.
- **US3 (P3)**: Depends on US1 boot state/event wiring; remains independently testable.

### Contract & Data-Model Mapping

- Contract `GET /model-boot/status` → T015, T030, T026, T028.
- Contract `POST /model-boot/provisioning/start` → T015, T029, T043.
- Contract `GET /model-boot/provisioning/state` + event `model-provisioning-state-changed` → T014, T015, T026, T046.
- Data entities `ProvisioningManifest`, `ManifestCategoryEntry` → T007, T008.
- Data entities `CategoryInstallRecord`, `ProvisioningSession`, `CategoryProvisioningState`, `BootReadinessSnapshot` → T009, T010, T034, T037, T042.

---

## Parallel Execution Examples

### User Story 1

```bash
# Parallelizable test tasks
T020, T021, T022

# Parallelizable UI component tasks
T024, T025
```

### User Story 2

```bash
# Parallelizable validation tests
T031, T032, T033
```

### User Story 3

```bash
# Parallelizable failure-path tests
T040, T041
```

---

## Implementation Strategy

### MVP First (US1)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3 (US1) and verify fresh-install gate behavior.
3. Demo/deploy MVP with deterministic first-run provisioning.

### Incremental Delivery

1. Add US2 for self-healing missing/corrupt recovery.
2. Add US3 for failure details + retry UX.
3. Finish with Phase 6 regression/polish.

### Team Parallelization

1. One developer on backend orchestration (T007–T019).
2. One developer on frontend boot gate (T023–T028).
3. Once US1 lands, split US2 backend repair work and US3 failure UX work.
