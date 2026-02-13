# Tasks: Re-enable Custom Auto Updates

**Input**: Design documents from `/specs/017-reenable-auto-updates/`  
**Prerequisites**: `plan.md` (required), `spec.md` (required), `research.md`, `data-model.md`, `contracts/updater-release-contract.md`, `quickstart.md`

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Establish fork updater automation scaffolding used by all stories.

- [x] T001 Create updater CI script directory docs in `scripts/ci/README-updater.md`
- [x] T002 Create updater config injection script scaffold in `scripts/ci/inject-updater-config.ps1`
- [x] T003 [P] Create updater config validation script scaffold in `scripts/ci/validate-updater-config.ps1`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core CI/build plumbing and app configuration required before user-story implementation.

**⚠️ CRITICAL**: No user story work should begin until this phase is complete.

- [x] T004 Wire build-time updater endpoint/key injection into `.github/workflows/build.yml`
- [x] T005 Add fail-fast checks for missing fork CI updater variables/secrets in `.github/workflows/build.yml`
- [x] T006 Update release workflow notes for fork-controlled stable publication in `.github/workflows/release.yml`
- [x] T007 Convert updater config to CI-injected placeholders in `src-tauri/tauri.conf.json`
- [x] T008 Preserve updater capability and update-check gating behavior in `src-tauri/src/lib.rs` and `src-tauri/capabilities/desktop.json`

**Checkpoint**: Foundation ready; user stories can now proceed.

---

## Phase 3: User Story 1 - Receive Trusted Updates After Reinstall (Priority: P1) 🎯 MVP

**Goal**: Ensure post-reinstall Windows clients receive trusted updates from fork-managed source/trust chain.

**Independent Test**: Build with fork CI endpoint/key values, reinstall from pre-cutover build, publish a newer signed build, and verify update discovery/install plus invalid-signature rejection.

- [x] T009 [US1] Implement endpoint/pubkey injection logic in `scripts/ci/inject-updater-config.ps1`
- [x] T010 [US1] Implement updater config validation (HTTPS endpoint + non-empty key) in `scripts/ci/validate-updater-config.ps1`
- [x] T011 [US1] Add updater configuration diagnostics during app startup in `src-tauri/src/lib.rs`
- [x] T012 [US1] Add CI execution step for updater config scripts in `.github/workflows/build.yml`
- [x] T013 [US1] Align update-check toggle guidance with fixed build-time config in `src/components/settings/UpdateChecksToggle.tsx`

**Checkpoint**: User Story 1 independently functional and verifiable.

---

## Phase 4: User Story 2 - Operate Release Process (Priority: P2)

**Goal**: Provide a repeatable fork-owned release runbook for signing, publishing, and verification.

**Independent Test**: A maintainer follows the runbook in a clean environment and completes one successful fork release publication without undocumented steps.

- [x] T014 [US2] Document fork updater secrets/variables provisioning in `docs/fork-updater-runbook.md`
- [x] T015 [US2] Document first cutover and recurring stable release procedure in `docs/fork-updater-runbook.md`
- [x] T016 [P] [US2] Create release verification evidence checklist in `docs/fork-updater-release-checklist.md`
- [x] T017 [US2] Link quickstart steps to canonical runbook/checklist paths in `specs/017-reenable-auto-updates/quickstart.md`
- [x] T018 [US2] Synchronize release contract with runbook responsibilities in `specs/017-reenable-auto-updates/contracts/updater-release-contract.md`

**Checkpoint**: User Story 2 independently functional and verifiable.

---

## Phase 5: User Story 3 - Handle Operational Failures Safely (Priority: P3)

**Goal**: Ensure failure paths (signature, endpoint, metadata, key rotation) are documented and enforced.

**Independent Test**: Simulate failure scenarios and confirm operators can follow documented recovery paths without unsafe release promotion.

- [x] T019 [US3] Add malformed metadata validation checks to release build flow in `.github/workflows/build.yml`
- [x] T020 [US3] Add rollback procedure for endpoint outage and bad metadata in `docs/fork-updater-runbook.md`
- [x] T021 [US3] Add signing key compromise and rotation playbook in `docs/fork-updater-runbook.md`
- [x] T022 [P] [US3] Create incident response template for updater outages in `docs/fork-updater-incident-template.md`
- [x] T023 [US3] Add failure-path drill steps to feature quickstart in `specs/017-reenable-auto-updates/quickstart.md`

**Checkpoint**: User Story 3 independently functional and verifiable.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final consistency, validation, and release readiness across stories.

- [x] T024 [P] Reconcile wording across `specs/017-reenable-auto-updates/plan.md`, `specs/017-reenable-auto-updates/research.md`, and `specs/017-reenable-auto-updates/data-model.md`
- [ ] T025 Validate quickstart end-to-end and record final checks in `specs/017-reenable-auto-updates/quickstart.md`
- [x] T026 [P] Add fork cutover release note entry in `CHANGELOG.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies.
- **Phase 2 (Foundational)**: Depends on Phase 1 and blocks all user stories.
- **Phase 3 (US1)**: Depends on Phase 2 and is the MVP slice.
- **Phase 4 (US2)**: Depends on Phase 2; can run after or alongside US1 once foundation is done.
- **Phase 5 (US3)**: Depends on Phase 2; can run after or alongside US2 once foundation is done.
- **Phase 6 (Polish)**: Depends on completion of desired user stories.

### User Story Dependencies

- **US1 (P1)**: No dependency on other stories after foundational work.
- **US2 (P2)**: No strict dependency on US1; references shared foundational artifacts only.
- **US3 (P3)**: No strict dependency on US1/US2; references shared foundational artifacts and runbook docs.

### Parallel Opportunities

- Setup: `T003` can run parallel with `T002`.
- US1: `T011` can run parallel with `T009`/`T010` after script scaffolds exist.
- US2: `T016` can run parallel with `T014`/`T015`.
- US3: `T022` can run parallel with `T020`/`T021`.
- Polish: `T024` and `T026` can run in parallel.

---

## Parallel Example: User Story 2

- Run `T014` and `T016` together (different files: runbook vs checklist).
- Then run `T017` and `T018` together (different files: quickstart vs contract).

---

## Implementation Strategy

### MVP First (US1 Only)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3 (US1) tasks `T009`-`T013`.
3. Validate trusted update discovery/install and invalid-signature rejection.

### Incremental Delivery

1. Deliver US1 (trusted fork updater path after reinstall).
2. Deliver US2 (repeatable release operation docs/checklists).
3. Deliver US3 (failure-mode controls and incident playbook).
4. Finish polish and release-note updates.

### Parallel Team Strategy

1. Team completes Setup + Foundational together.
2. After foundational checkpoint:
   - Dev A: US1 (`T009`-`T013`)
   - Dev B: US2 (`T014`-`T018`)
   - Dev C: US3 (`T019`-`T023`)
3. Merge for Phase 6 polish and final validation.
