# Feature Specification: First-Run Model Provisioning Gate

**Feature Branch**: `019-model-provisioning-gate`  
**Created**: 2026-02-13  
**Status**: Draft  
**Input**: User description: "First-run model provisioning + self-healing defaults across STT, local LLM, and TTS while keeping model dropdowns debug-only"

## Clarifications

### Session 2026-02-13

- Q: Should startup provisioning enforce manifest version upgrades when an older but valid model is already installed? → A: Only provision when a category is missing/invalid; do not auto-upgrade already valid older versions.

## User Scenarios & Testing _(mandatory)_

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.

  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - Complete First-Run Setup (Priority: P1)

As a new user, I can open the app and wait through a single setup flow that prepares required speech and AI capabilities before I can use the rest of the product.

**Why this priority**: Without this, first-time users can enter the app with missing core capabilities and immediately encounter failures.

**Independent Test**: On a clean install with no local models present, launching the app should show only the setup flow until all required model categories are ready, then transition automatically to normal app usage.

**Acceptance Scenarios**:

1. **Given** no required local models are installed, **When** the app starts, **Then** the app shows a blocking setup screen instead of the main app.
2. **Given** setup is in progress, **When** all required categories become ready, **Then** the app automatically transitions to the main app without extra user action.
3. **Given** all required categories are already ready, **When** the app starts, **Then** the app opens normally and does not show the setup screen.

---

### User Story 2 - Recover from Missing or Broken Models (Priority: P2)

As a returning user, I get automatic repair behavior if any required model is missing or unusable, so the app self-heals instead of failing unpredictably.

**Why this priority**: Local files can be deleted or corrupted; recovery must be automatic to keep reliability high.

**Independent Test**: After an initially successful setup, remove one required model category and relaunch; the setup flow should reappear and restore the missing category before normal app use resumes.

**Acceptance Scenarios**:

1. **Given** one required model category is missing at startup, **When** the app launches, **Then** setup runs again and restores the missing category.
2. **Given** a required model category is present but invalid, **When** the app launches, **Then** setup treats it as not ready and repairs it before allowing normal app usage.

---

### User Story 3 - Understand and Retry Failures (Priority: P3)

As a user in poor network or low-disk conditions, I can see setup progress, understand failures, and retry setup without restarting or reinstalling.

**Why this priority**: Clear recovery paths reduce abandonment and support burden when provisioning fails.

**Independent Test**: Simulate network failure or insufficient disk; the setup screen should move affected categories to failed state, surface details, and allow retry that continues provisioning once conditions improve.

**Acceptance Scenarios**:

1. **Given** setup fails for one or more categories, **When** failure is detected, **Then** the screen shows failed status and a clear retry action.
2. **Given** setup has at least one failure, **When** the user requests details, **Then** the UI displays actionable error detail and where to find diagnostics.
3. **Given** a transient failure is resolved, **When** the user retries setup, **Then** setup resumes and completes without requiring reinstall.

---

### Edge Cases

- Startup occurs with no internet connectivity and no required models present.
- A previous setup attempt left partial artifacts from an interrupted download.
- Available disk space is insufficient for one or more required model categories.
- One category becomes ready while another remains failed for an extended time.
- A model directory exists but required entry file is missing or unreadable.
- A model is deleted while the app is running after startup readiness was confirmed.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: The system MUST evaluate readiness for three required model categories at each startup: speech-to-text, local language model, and text-to-speech.
- **FR-002**: The system MUST block access to the main app experience whenever at least one required category is not ready at startup.
- **FR-003**: The setup experience MUST present per-category status using this lifecycle: Queued, Downloading, Installing, Verifying, Ready, Failed.
- **FR-004**: The setup experience MUST show per-category progress percentage when progress data is available.
- **FR-005**: The system MUST install deterministic default models for each required category without requiring user model selection in production mode.
- **FR-006**: The system MUST verify each category before marking it Ready by validating required install artifacts and executing category-specific probe criteria: STT model metadata can be opened by the STT engine, LLM default artifact resolves to a readable local model path, and TTS model plus config can be loaded for synthesis initialization.
- **FR-007**: The system MUST treat partial, missing, or invalid category artifacts as not ready.
- **FR-008**: The system MUST not show the setup experience on startup when all required categories are ready.
- **FR-009**: The system MUST re-run setup automatically on a future startup if any required category becomes not ready.
- **FR-010**: The setup experience MUST provide a retry action whenever one or more categories are in failed state.
- **FR-011**: The setup experience MUST provide an optional details view that surfaces failure reason and diagnostics location.
- **FR-012**: The system MUST transition a category to Ready only after install completion, integrity checks (when specified by manifest), and category probe success are all recorded for that category.
- **FR-013**: The system MUST keep production users from selecting alternative models through bottom status bar dropdown controls.
- **FR-014**: The system MUST preserve existing debug-only model dropdown behavior in debug mode.
- **FR-015**: If a required category becomes unavailable during runtime, the system MUST avoid crashing and MUST show a non-blocking in-app warning (banner or toast) that repair will run on next restart, including a restart action when available.
- **FR-016**: On startup, the system MUST NOT re-provision a category solely because its installed model version is older than the current default manifest version, provided the installed model is valid and ready.

### Assumptions

- Exactly three required categories are in scope for readiness: speech-to-text, local language model, and text-to-speech.
- Default model selections are defined centrally and versioned so they can be updated in future releases.
- Setup runs automatically in both production and debug builds, while debug-only dropdown controls remain available only in debug mode after readiness is achieved.
- Failures are recoverable through retry when external conditions improve (for example network availability or disk space).
- Existing app diagnostics mechanisms are available to expose detailed failure information.
- Valid installed models remain acceptable across default-manifest version changes unless they become missing or fail readiness validation.

### Dependencies

- Availability of hosted default model artifacts for all required categories.
- Ability to persist model readiness/install metadata across app restarts.
- Existing startup flow can defer normal app entry until readiness is complete.

### Key Entities _(include if feature involves data)_

- **Model Category Requirement**: A required capability group (speech-to-text, local language model, text-to-speech) with fields for readiness status, current phase, progress, and last failure.
- **Default Model Definition**: A versioned default artifact definition for one category, including identity, source reference, integrity expectations, and expected install entry artifact.
- **Installed Model Record**: Persisted record of the currently installed default per category, including installed version, verification outcome, and install timestamp.
- **Provisioning Session**: A startup-bounded process instance that tracks overall setup state and per-category transitions until completion or failure.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: On clean installs with stable network and sufficient disk space, at least 95% of first-run sessions reach full ready state without manual troubleshooting.
- **SC-002**: On startups where all required categories are already ready, at least 99% of launches bypass setup and enter the main app directly.
- **SC-003**: In recovery testing where one required category is removed after prior success, 100% of next startups re-enter setup and restore readiness before main app access.
- **SC-004**: In controlled transient-failure tests (offline or temporary download failure), at least 90% of users can complete setup successfully within one retry after conditions are restored.
- **SC-005**: During setup failures, 100% of failed sessions surface both a retry action and accessible failure details.
