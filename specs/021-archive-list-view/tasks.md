# Tasks: Archives (No Deletion) + Archive List View

**Input**: Design documents from `/specs/021-archive-list-view/`  
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Include unit and integration tasks as requested by the feature specification.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Every task includes an exact file path

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare feature documentation scaffolding and test placeholders for implementation.

- [ ] T001 Create archive feature task scaffold references in specs/021-archive-list-view/tasks.md
- [ ] T002 [P] Add archive feature contract placeholder notes in specs/021-archive-list-view/contracts/archive-history.openapi.yaml
- [ ] T003 [P] Add archive validation checklist notes in specs/021-archive-list-view/quickstart.md

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core data and API foundations required before user stories can be implemented.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [ ] T004 Add migration for `archived_at` and `updated_at` columns in src-tauri/src/managers/history.rs
- [ ] T005 Add archive query indexes (`archived_at`, `archived_at + updated_at`) in src-tauri/src/managers/history.rs
- [ ] T006 Backfill `updated_at` for existing rows during migration in src-tauri/src/managers/history.rs
- [ ] T007 Extend `HistoryEntry` model with archive/update fields in src-tauri/src/managers/history.rs
- [ ] T008 Add shared archive list query/result structs in src-tauri/src/commands/history.rs
- [ ] T009 Register new archive commands in invoke handler in src-tauri/src/lib.rs
- [ ] T010 Regenerate command bindings for new history APIs in src/bindings.ts
- [ ] T011 Add backend migration/unit safety tests for new schema fields in src-tauri/src/managers/history.rs

**Checkpoint**: Foundation ready - user story implementation can now begin.

---

## Phase 3: User Story 1 - Archive instead of delete (Priority: P1) 🎯 MVP

**Goal**: Replace transcript deletion with archive and remove archived items from default History immediately.

**Independent Test**: Archive an existing History entry and verify it disappears from default History while record remains in storage.

### Tests for User Story 1

- [ ] T012 [P] [US1] Add manager unit tests for archive idempotency and missing-ID errors in src-tauri/src/managers/history.rs
- [ ] T013 [P] [US1] Add command-layer tests for archive command responses in src-tauri/src/commands/history.rs
- [ ] T014 [P] [US1] Add History UI integration test for archive replacing delete in src/components/settings/history/HistorySettings.archive.test.tsx

### Implementation for User Story 1

- [ ] T015 [US1] Implement `archive_entry` manager method with idempotent behavior in src-tauri/src/managers/history.rs
- [ ] T016 [US1] Update `get_history_entries` query to exclude archived by default in src-tauri/src/managers/history.rs
- [ ] T017 [US1] Replace `delete_history_entry` command with `archive_history_entry` in src-tauri/src/commands/history.rs
- [ ] T018 [US1] Remove delete command registration and add archive command registration in src-tauri/src/lib.rs
- [ ] T019 [US1] Replace History row delete action with Archive action in src/components/settings/history/HistorySettings.tsx
- [ ] T020 [US1] Update event-driven reload path after archive mutation in src/components/settings/history/HistorySettings.tsx
- [ ] T021 [US1] Update i18n keys from delete wording to archive wording in src/i18n/locales/en/translation.json
- [ ] T022 [US1] Update transcript typeahead history source to default active-only behavior in src/hooks/useTranscriptTypeaheadProvider.ts

**Checkpoint**: User Story 1 is independently functional and shippable as MVP.

---

## Phase 4: User Story 2 - Browse archived transcripts (Priority: P2)

**Goal**: Provide top-level Archive navigation with paginated archived list, fixed page size 50, deterministic sorting, and search.

**Independent Test**: Open Archive from sidebar and verify paginated archived results, search behavior, loading states, and empty-state navigation.

### Tests for User Story 2

- [ ] T023 [P] [US2] Add manager query tests for archived paging/sorting/search behavior in src-tauri/src/managers/history.rs
- [ ] T024 [P] [US2] Add command tests for `list_archived_history_entries` validation in src-tauri/src/commands/history.rs
- [ ] T025 [P] [US2] Add Archive view UI test for pagination and empty state in src/components/settings/history/ArchiveSettings.test.tsx

### Implementation for User Story 2

- [ ] T026 [US2] Implement archived list query method with fixed limit and deterministic order in src-tauri/src/managers/history.rs
- [ ] T027 [US2] Implement `list_archived_history_entries` command with offset/query/date filters in src-tauri/src/commands/history.rs
- [ ] T028 [US2] Add Archive section to sidebar configuration in src/components/Sidebar.tsx
- [ ] T029 [US2] Wire Archive section rendering route in src/App.tsx
- [ ] T030 [US2] Create Archive list component with loading state and prev/next controls in src/components/settings/history/ArchiveSettings.tsx
- [ ] T031 [US2] Add Archive list commands and types to bindings wrapper usage in src/bindings.ts
- [ ] T032 [US2] Add new sidebar and archive view translation keys in src/i18n/locales/en/translation.json

**Checkpoint**: User Stories 1 and 2 both work independently.

---

## Phase 5: User Story 3 - Unarchive to restore history visibility (Priority: P3)

**Goal**: Support unarchive from Archive list so entries return to default History and are removed from Archive.

**Independent Test**: Unarchive an archived transcript and verify synchronized movement between Archive and History views.

### Tests for User Story 3

- [ ] T033 [P] [US3] Add manager unit tests for unarchive idempotency and missing-ID handling in src-tauri/src/managers/history.rs
- [ ] T034 [P] [US3] Add command tests for `unarchive_history_entry` responses in src-tauri/src/commands/history.rs
- [ ] T035 [P] [US3] Add Archive UI integration test for unarchive list movement in src/components/settings/history/ArchiveSettings.test.tsx

### Implementation for User Story 3

- [ ] T036 [US3] Implement `unarchive_entry` manager method and history-updated emission in src-tauri/src/managers/history.rs
- [ ] T037 [US3] Implement `unarchive_history_entry` command in src-tauri/src/commands/history.rs
- [ ] T038 [US3] Add row-level Unarchive action handler in src/components/settings/history/ArchiveSettings.tsx
- [ ] T039 [US3] Reconcile History and Archive refresh logic after unarchive in src/components/settings/history/HistorySettings.tsx
- [ ] T040 [US3] Update quickstart verification steps for unarchive flow in specs/021-archive-list-view/quickstart.md

**Checkpoint**: All user stories are independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final consistency, contracts, and regression validation across all stories.

- [ ] T041 [P] Align contract examples with implemented command payloads in specs/021-archive-list-view/contracts/archive-history.openapi.yaml
- [ ] T042 Remove obsolete delete wording from related docs in specs/021-archive-list-view/spec.md
- [ ] T043 [P] Run backend regression tests for history manager/commands in src-tauri/src/managers/history.rs
- [ ] T044 [P] Run frontend regression tests for History and Archive views in src/components/settings/history/
- [ ] T045 Verify generated bindings compile with new archive commands in src/bindings.ts
- [ ] T046 Run end-to-end quickstart validation and record results in specs/021-archive-list-view/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - blocks all user stories
- **User Stories (Phases 3-5)**: Depend on Foundational completion
  - US1 (P1) should ship first as MVP
  - US2 (P2) and US3 (P3) can proceed after foundational phase; US3 depends on Archive list UI from US2 for full UX path
- **Polish (Phase 6)**: Depends on completion of selected user stories

### User Story Dependencies

- **US1 (P1)**: Starts after Phase 2; independent MVP slice
- **US2 (P2)**: Starts after Phase 2; independent Archive browse slice
- **US3 (P3)**: Starts after Phase 2, but uses Archive UI surface delivered in US2 for end-user flow

### Within Each User Story

- Tests first (fail before implementation)
- Manager logic before command wrappers
- Command wrappers before UI wiring
- UI actions before i18n and validation pass

### Parallel Opportunities

- Setup tasks marked [P] can run in parallel
- Foundational tests and binding updates can run in parallel after schema work
- Within each story, test tasks marked [P] can run in parallel
- US2 and US3 backend command tests can be prepared in parallel once foundational APIs are defined

---

## Parallel Example: User Story 1

```bash
Task: "T012 [US1] manager archive idempotency tests in src-tauri/src/managers/history.rs"
Task: "T013 [US1] archive command tests in src-tauri/src/commands/history.rs"
Task: "T014 [US1] History archive UI test in src/components/settings/history/HistorySettings.archive.test.tsx"
```

## Parallel Example: User Story 2

```bash
Task: "T023 [US2] archived paging/sort/search tests in src-tauri/src/managers/history.rs"
Task: "T024 [US2] archived list command tests in src-tauri/src/commands/history.rs"
Task: "T025 [US2] Archive pagination/empty-state UI test in src/components/settings/history/ArchiveSettings.test.tsx"
```

## Parallel Example: User Story 3

```bash
Task: "T033 [US3] unarchive idempotency tests in src-tauri/src/managers/history.rs"
Task: "T034 [US3] unarchive command tests in src-tauri/src/commands/history.rs"
Task: "T035 [US3] unarchive movement UI test in src/components/settings/history/ArchiveSettings.test.tsx"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 and Phase 2
2. Complete Phase 3 (US1)
3. Validate US1 independently (archive replaces delete and active history exclusion)
4. Demo/deploy MVP behavior

### Incremental Delivery

1. Ship US1 (archive replacement)
2. Add US2 (archive navigation and list browsing)
3. Add US3 (unarchive restore flow)
4. Finish with Phase 6 polish and regression validation

### Parallel Team Strategy

1. Team completes Setup + Foundational together
2. Then split by story:
   - Developer A: US1 UI + command wiring
   - Developer B: US2 Archive list + navigation
   - Developer C: US3 unarchive and reconciliation
3. Merge at Phase 6 for contract/doc/test finalization

---

## Notes

- [P] tasks are scoped to different files or independent test authoring work
- [US#] labels provide traceability from task to user story
- Each story remains independently testable at its checkpoint
- No tasks add audit export, cryptographic signing, or cloud sync behavior changes
