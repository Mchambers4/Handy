# Tasks: Officer Review & Finalize Workflow

**Input**: Design documents from `/specs/025-officer-review-finalize/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: This feature explicitly requires minimal automated tests; backend and targeted frontend test tasks are included per user story.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create scaffolding for report version domain, command surface, and UI copy/types.

- [ ] T001 Create report-versions manager scaffold in src-tauri/src/managers/report_versions.rs and export it in src-tauri/src/managers/mod.rs
- [ ] T002 Create report-versions command scaffold in src-tauri/src/commands/report_versions.rs and export it in src-tauri/src/commands/mod.rs
- [ ] T003 [P] Add report-version and pass-on TypeScript types in src/lib/types.ts
- [ ] T004 [P] Add officer-language copy keys for review actions/status in src/i18n/locales/en/translation.json

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Implement schema and shared wiring that all user stories depend on.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [ ] T005 Add `report_versions` migration (table + indexes + unique constraint) in src-tauri/src/managers/history.rs
- [ ] T006 Implement shared `ReportVersion`/`ReportVersionSummary` structs and mapping helpers in src-tauri/src/managers/report_versions.rs
- [ ] T007 Implement shared `report-versions-updated` and `pass-on-status-updated` event emit helpers in src-tauri/src/managers/report_versions.rs
- [ ] T008 Register `ReportVersionsManager` lifecycle wiring in src-tauri/src/lib.rs
- [ ] T009 Register new report-version commands in Tauri invoke handler in src-tauri/src/lib.rs
- [ ] T010 Regenerate and commit command/type bindings in src/bindings.ts
- [ ] T011 Create frontend report-versions hook/store baseline in src/hooks/useReportVersions.ts

**Checkpoint**: Foundation complete; user stories can now be implemented and tested independently.

---

## Phase 3: User Story 1 - Create, edit, and finalize report safely (Priority: P1) 🎯 MVP

**Goal**: Let officers review Transcript → Follow-Up Q&A → Draft Report, manually edit, save immutable versions, view history, and finalize into read-only final versions.

**Independent Test**: Generate a draft, manually edit, save draft, finalize, and verify previous versions remain immutable and selectable.

### Tests for User Story 1

- [ ] T012 [P] [US1] Add migration/schema test for `report_versions` table and indexes in src-tauri/tests/report_versions_schema.rs
- [ ] T013 [P] [US1] Add version numbering increment test per `history_entry_id` in src-tauri/tests/report_versions_numbering.rs
- [ ] T014 [P] [US1] Add finalize behavior test ensuring new `final` version is created in src-tauri/tests/report_versions_finalize.rs
- [ ] T015 [P] [US1] Add list/get ordering and status retrieval test in src-tauri/tests/report_versions_query.rs

### Implementation for User Story 1

- [ ] T016 [US1] Implement `list_report_versions(history_entry_id)` and `get_report_version(version_id)` in src-tauri/src/managers/report_versions.rs
- [ ] T017 [US1] Implement `create_report_version_from_manual(history_entry_id, content)` with `manual_modified=1` in src-tauri/src/managers/report_versions.rs
- [ ] T018 [US1] Implement `finalize_report_version(version_id)` to create a NEW `final` version clone in src-tauri/src/managers/report_versions.rs
- [ ] T019 [US1] Expose list/get/create-manual/finalize command handlers in src-tauri/src/commands/report_versions.rs
- [ ] T020 [US1] Add command exports and specta registration for report-version commands in src-tauri/src/commands/mod.rs and src-tauri/src/lib.rs
- [ ] T021 [US1] Add Draft Report editable state, dirty tracking, and `Save Draft` action in src/components/settings/history/HistorySettings.tsx
- [ ] T022 [US1] Add View Versions selector (newest-first) and read-only default loading in src/components/settings/history/HistorySettings.tsx
- [ ] T023 [US1] Add `Make Editable Copy` flow creating new manual draft version in src/components/settings/history/HistorySettings.tsx
- [ ] T024 [US1] Add `Finalize Report` flow that saves unsaved edits then creates/selects new final version in src/components/settings/history/HistorySettings.tsx
- [ ] T025 [US1] Enforce final-version read-only editor behavior and section order rendering in src/components/settings/history/HistorySettings.tsx
- [ ] T026 [US1] Wire report-version list/get/save/finalize calls and local cache refresh in src/hooks/useReportVersions.ts

**Checkpoint**: US1 is independently functional and delivers MVP review/finalize workflow with immutable version history.

---

## Phase 4: User Story 2 - Regenerate without clobbering edits (Priority: P2)

**Goal**: Ensure all LLM-driven updates and follow-up actions create new versions and never overwrite officer-authored drafts.

**Independent Test**: From a manual draft, run Ask Follow-Up Questions and Update Draft repeatedly; each update creates a new version and leaves older versions unchanged.

### Tests for User Story 2

- [ ] T027 [P] [US2] Add backend test ensuring `create_report_version_from_llm` increments version and preserves prior content in src-tauri/tests/report_versions_llm_create.rs
- [ ] T028 [P] [US2] Add frontend test ensuring `Update Draft` produces a new selected version without mutating prior version in src/test/history/reviewUpdateDraftVersioning.test.tsx

### Implementation for User Story 2

- [ ] T029 [US2] Implement `create_report_version_from_llm(history_entry_id, content, source_type)` in src-tauri/src/managers/report_versions.rs
- [ ] T030 [US2] Add `create_report_version_from_llm` command handler and event emission in src-tauri/src/commands/report_versions.rs
- [ ] T031 [US2] Update regenerate-narrative flow to persist returned narrative as NEW version via bindings in src/components/settings/history/HistorySettings.tsx
- [ ] T032 [US2] Keep follow-up question generation path isolated from draft mutation in src/components/settings/history/HistorySettings.tsx
- [ ] T033 [US2] Rename officer-facing labels (`Ask Follow-Up Questions`, `Update Draft`, `Copy for RMS`, `Copy Full Report (with Q&A)`) in src/i18n/locales/en/translation.json and usage in src/components/settings/history/HistorySettings.tsx
- [ ] T034 [US2] Replace empty follow-up status copy with `All required details appear complete.` in src/components/settings/history/HistorySettings.tsx and src/i18n/locales/en/translation.json
- [ ] T035 [US2] Ensure copy actions use currently selected version content (`Copy for RMS` and full payload with transcript+Q&A) in src/components/settings/history/HistorySettings.tsx

**Checkpoint**: US2 is independently functional and guarantees non-overwrite behavior for all regeneration/update paths.

---

## Phase 5: User Story 3 - Send finalized pass-on to downstream queue (Priority: P3)

**Goal**: Add end-to-end pass-on submission plumbing (stubbed backend) with queued status UX and duplicate-send protection.

**Independent Test**: With a final version selected, Send Pass-On queues successfully and disables duplicate send while queued; without a final version, send remains disabled.

### Tests for User Story 3

- [ ] T036 [P] [US3] Add backend test for `submit_pass_on` queued response and status event payload in src-tauri/tests/report_versions_pass_on.rs
- [ ] T037 [P] [US3] Add frontend test for send enable/disable and queued duplicate prevention in src/test/history/passOnStatusFlow.test.tsx

### Implementation for User Story 3

- [ ] T038 [US3] Implement `submit_pass_on(history_entry_id, final_version_id)` stub with queued status result in src-tauri/src/managers/report_versions.rs
- [ ] T039 [US3] Add `submit_pass_on` command handler in src-tauri/src/commands/report_versions.rs
- [ ] T040 [US3] Emit `pass-on-status-updated` event from pass-on submission path in src-tauri/src/managers/report_versions.rs
- [ ] T041 [US3] Add `Send Pass-On` primary action and final-version gating in src/components/settings/history/HistorySettings.tsx
- [ ] T042 [US3] Add queued-state lockout and terminal non-queued resubmission logic in src/components/settings/history/HistorySettings.tsx
- [ ] T043 [US3] Subscribe to `pass-on-status-updated` and `report-versions-updated` events for UI status refresh in src/components/settings/history/HistorySettings.tsx

**Checkpoint**: US3 is independently functional with complete UI → command → event pass-on stub flow.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final consistency, documentation alignment, and verification.

- [ ] T044 [P] Update feature verification notes for completed review/pass-on scenarios in specs/025-officer-review-finalize/quickstart.md
- [ ] T045 [P] Sync contract adjustments with implemented payloads in specs/025-officer-review-finalize/contracts/report-versions.openapi.yaml
- [ ] T046 Run targeted backend/frontend tests and record final verification outcomes in specs/025-officer-review-finalize/plan.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies.
- **Phase 2 (Foundational)**: Depends on Phase 1 and blocks all user stories.
- **Phase 3 (US1)**: Depends on Phase 2; establishes MVP review/finalize workflow.
- **Phase 4 (US2)**: Depends on Phase 2 and leverages US1 editing/version foundations.
- **Phase 5 (US3)**: Depends on Phase 2 and US1 final-version availability path.
- **Phase 6 (Polish)**: Depends on completion of desired user stories.

### User Story Dependencies

- **US1 (P1)**: No dependency on other stories after Foundational completion.
- **US2 (P2)**: Requires US1 version read/write primitives but remains independently testable for regeneration safety.
- **US3 (P3)**: Requires finalized version availability from US1 but remains independently testable for pass-on status behavior.

### Within Each User Story

- Tests should be written before implementation and fail initially.
- Backend manager logic before command handlers.
- Commands/bindings before frontend wiring.
- UI behavior and event subscriptions before final copy/UX polishing.

---

## Parallel Execution Examples

### User Story 1

- Run in parallel: T012, T013, T014, T015 (different backend test files)
- Run in parallel: T021 and T026 after T019/T020 (different frontend files)

### User Story 2

- Run in parallel: T027 and T028 (backend vs frontend tests)
- Run in parallel: T033 and T035 after T031 (copy/labels vs copy-output logic)

### User Story 3

- Run in parallel: T036 and T037 (backend vs frontend tests)
- Run in parallel: T041 and T043 after T039/T040 (UI action vs event subscriptions)

---

## Implementation Strategy

### MVP First (US1 only)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3 (US1).
3. Validate US1 independent test end-to-end.
4. Demo/deploy MVP if stable.

### Incremental Delivery

1. Deliver US1 review/edit/finalize with immutable versions.
2. Add US2 non-overwrite regenerate/follow-up behavior.
3. Add US3 pass-on queued workflow.
4. Finish with Phase 6 verification and contract/doc sync.

### Parallel Team Strategy

1. Team completes Setup + Foundational together.
2. Then split implementation tracks:
   - Dev A: US1 backend + frontend versioning/finalize UX
   - Dev B: US2 regenerate/follow-up safety and copy updates
   - Dev C: US3 pass-on command/event and send-state UX
