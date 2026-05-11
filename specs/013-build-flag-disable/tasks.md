---
description: "Task list for Build Flag for Internal LLM"
---

# Tasks: Build Flag for Internal LLM

**Input**: Design documents from /specs/013-build-flag-disable/
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/openapi.yaml

## Phase 1: Setup (Shared Infrastructure)

- [x] T001 Add Cargo feature definition and defaults for internal LLM in src-tauri/Cargo.toml

---

## Phase 2: Foundational (Blocking Prerequisites)

- [x] T002 Extend PostProcessProvider with availability fields in src-tauri/src/settings.rs
- [x] T003 Update default provider list and default provider selection to respect internal-llm in src-tauri/src/settings.rs
- [x] T004 Add settings migration to fallback when Internal is unavailable in src-tauri/src/settings.rs
- [x] T005 Update provider validation to reject unavailable providers in src-tauri/src/shortcut/mod.rs
- [x] T006 Regenerate tauri-specta bindings after provider shape changes in src/bindings.ts

**Checkpoint**: Provider availability and fallback logic are in place for all platforms.

---

## Phase 3: User Story 1 - Build Without Internal LLM (Priority: P1) 🎯 MVP

**Goal**: Build without internal local LLM artifacts when the feature flag is disabled.

**Independent Test**: Run a macOS build with the feature disabled and confirm no llama.cpp build step is invoked.

### Implementation

- [x] T007 [US1] Gate llama.cpp build and copy steps behind the feature flag in src-tauri/build.rs
- [x] T008 [P] [US1] Add feature-gated local LLM module exports/stubs in src-tauri/src/local_llm/mod.rs and src-tauri/src/local_llm/runner.rs
- [x] T009 [US1] Gate local LLM server helpers and hello command behind the feature flag in src-tauri/src/local_llm/server.rs and src-tauri/src/commands/local_llm.rs
- [x] T010 [US1] Register or remove local LLM hello command based on feature flag in src-tauri/src/lib.rs
- [x] T011 [US1] Hide or disable the Local LLM Hello debug panel when internal LLM is off in src/components/settings/debug/DebugSettings.tsx and src/components/settings/debug/LocalLlmHello.tsx

**Checkpoint**: Build completes with internal LLM disabled and no internal LLM UI is exposed.

---

## Phase 4: User Story 2 - Internal Processing Only When Selected (Priority: P2)

**Goal**: Internal processing runs only when Internal is explicitly selected.

**Independent Test**: Select a non-internal provider and confirm internal processing is never invoked.

### Implementation

- [x] T012 [US2] Guard internal post-processing paths by provider selection and availability in src-tauri/src/actions.rs
- [x] T013 [US2] Audit QA helper flows to ensure embedded runner is used only for Internal provider in src-tauri/src/local_llm/qa.rs

**Checkpoint**: External providers never trigger internal LLM paths.

---

## Phase 5: User Story 3 - Internal Option Disabled When Flagged (Priority: P3)

**Goal**: Internal provider is disabled when internal LLM support is off.

**Independent Test**: Build with internal LLM disabled and verify Internal is unavailable in the provider list.

### Implementation

- [x] T014 [US3] Disable unavailable providers in state mapping for the provider dropdown in src/components/settings/PostProcessingSettingsApi/usePostProcessProviderState.ts
- [x] T015 [P] [US3] Show disabled provider reasons in the dropdown UI in src/components/ui/Dropdown.tsx and src/components/settings/PostProcessingSettingsApi/ProviderSelect.tsx
- [x] T016 [US3] Add a UI notice when Internal is disabled and selection falls back in src/components/settings/post-processing/PostProcessingSettings.tsx
- [x] T017 [P] [US3] Add i18n strings for internal-disabled messaging in src/i18n/locales/en/translation.json and propagate to other locale files under src/i18n/locales/\*/translation.json

**Checkpoint**: Internal is disabled in the UI and users are informed when it is unavailable.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [x] T018 Update quickstart guidance for the feature flag in specs/013-build-flag-disable/quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- Setup (Phase 1) must complete before Foundational (Phase 2).
- Foundational (Phase 2) must complete before any user story work.
- User Story 1 (Phase 3) is the MVP and can start after Foundational.
- User Story 2 and 3 can proceed after Foundational and in parallel with each other, if staffed.
- Polish (Phase 6) runs after the required user stories are complete.

### User Story Dependencies

- US1 depends on Foundational.
- US2 depends on Foundational.
- US3 depends on Foundational.

---

## Parallel Execution Examples

### User Story 1

- T008 can run in parallel with T007 after T001 completes.
- T011 can run in parallel with T009 after T002-T006 complete.

### User Story 3

- T015 and T017 can run in parallel after T014.

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Setup and Foundational phases.
2. Implement User Story 1 tasks (T007-T011).
3. Validate the build with internal LLM disabled.

### Incremental Delivery

1. Deliver US1 and validate build gating.
2. Deliver US2 to ensure correct provider routing.
3. Deliver US3 to disable Internal in UI and add messaging.
4. Finish with quickstart updates.
