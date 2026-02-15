# Feature Specification: BP Notes Onboarding Model Bundle Install

**Feature Branch**: `024-model-bundle-onboarding`  
**Created**: 2026-02-15  
**Status**: Draft  
**Input**: User description: "SPECKIT SPECIFY — BP Notes onboarding single models.zip download + extract + cleanup, replacing separate model downloads with one bundle and phase-based progress/error handling."

## Clarifications

### Session 2026-02-15

- Q: What deterministic replacement behavior should extraction use when target folders already contain files? → A: In-place overwrite matching files and keep non-conflicting existing files.
- Q: How should requested version vs returned package version be handled? → A: Use server-returned package version as authoritative and install that version.
- Q: What should happen if zip cleanup deletion fails after successful validation? → A: Continue onboarding success silently for users and log diagnostics only.
- Q: How should retry attempts be bounded across failure phases? → A: Use bounded retries per phase, then require explicit re-download restart.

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

### User Story 1 - Install model bundle in one flow (Priority: P1)

As a first-time user who has entered a valid API key, I complete onboarding through one model bundle download and preparation flow, so setup is simpler and faster to understand.

**Why this priority**: This is the core onboarding value and directly replaces the current multi-download experience.

**Independent Test**: On a fresh install, complete the key step and verify onboarding performs one bundle download, one preparation phase, folder validation, and then advances.

**Acceptance Scenarios**:

1. **Given** onboarding has a valid API key, **When** setup starts, **Then** the app requests one model package URL and begins one bundle download with progress feedback.
2. **Given** the bundle download completes, **When** preparation starts, **Then** the app extracts package contents into the app data root, validates required folders, removes the package file, and proceeds to the next existing onboarding step.

---

### User Story 2 - Recover from download or preparation errors (Priority: P2)

As a user with intermittent failures, I receive phase-specific errors and repair actions, so I can recover without abandoning onboarding.

**Why this priority**: Reliable recovery reduces failed installs and support burden.

**Independent Test**: Simulate auth, network, and extraction failures and verify the UI shows the correct action path for each phase.

**Acceptance Scenarios**:

1. **Given** the package request returns an authentication failure, **When** onboarding handles the error, **Then** the user sees a key-invalid message and can return to the key step.
2. **Given** download fails due to network interruption, **When** the user selects retry, **Then** the app retries download and does not keep unusable partial package data.
3. **Given** extraction fails after a complete download, **When** onboarding shows recovery actions, **Then** the user can retry extraction using the existing package or restart from re-download.

---

### User Story 3 - Diagnose installs with structured signals (Priority: P3)

As a support or engineering operator, I can inspect structured install phase signals with correlation information, so field failures can be triaged quickly.

**Why this priority**: Diagnostics are essential for reliable rollout, but secondary to core install completion.

**Independent Test**: Run successful and failing setup attempts and verify phase progress and error events/logs contain the expected fields without sensitive data.

**Acceptance Scenarios**:

1. **Given** onboarding performs package download and extraction, **When** diagnostics are captured, **Then** progress and completion signals include phase, counters, and correlation information.
2. **Given** onboarding encounters an error, **When** an error signal is emitted, **Then** it includes phase and error classification while excluding API key contents.

---

### Edge Cases

- Package metadata is returned but total file size is unknown: progress remains meaningful with downloaded bytes even if percent/ETA is unavailable.
- Bundle archive is missing one required top-level folder: validation fails and onboarding presents repair actions.
- Existing `models`, `tts_models`, or `llm_models` content already exists: extraction overwrites matching paths and preserves non-conflicting existing files.
- Archive contains path traversal entries or absolute paths: extraction rejects unsafe entries and reports an extraction error.
- Download succeeds but cleanup deletion fails: onboarding still completes successfully and records cleanup diagnostics for operators.
- Validation passes for folders but one folder is empty: install is treated as invalid and user is guided to repair.
- Repeated phase failures exceed retry budget: phase retries stop and onboarding requires explicit re-download restart.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: The system MUST replace the existing multi-group onboarding model acquisition flow with one bundle-based install flow after successful API key verification.
- **FR-002**: The system MUST request model package metadata from the existing authenticated package-metadata service contract.
- **FR-003**: The system MUST download exactly one model bundle package per install attempt and present it as one download step to users.
- **FR-004**: The system MUST emit download-phase progress updates that include downloaded bytes and, when available, total bytes and percent.
- **FR-005**: The system MUST transition from download phase to preparation phase after package download completes.
- **FR-006**: The preparation phase MUST extract bundle contents directly into the app data root so `models/`, `tts_models/`, and `llm_models/` become top-level sibling folders in that root.
- **FR-007**: The system MUST prevent archive path traversal by rejecting entries that are absolute, parent-traversing, or otherwise resolve outside the app data root.
- **FR-008**: The system MUST create missing destination directories as needed during extraction.
- **FR-009**: The system MUST apply deterministic in-place overwrite behavior during extraction by replacing files at matching paths while preserving non-conflicting existing files in target folders.
- **FR-010**: The system MUST validate post-preparation state by confirming existence of `models`, `tts_models`, and `llm_models` folders and at least one file within each folder.
- **FR-011**: The system MUST attempt to delete the downloaded package file after successful extraction and validation.
- **FR-012**: The system MUST retain the downloaded package file if extraction fails, enabling retry of extraction without mandatory re-download.
- **FR-013**: The system MUST remove partial package data when a download attempt fails before completion.
- **FR-014**: The onboarding flow MUST support states `idle`, `requesting_url`, `downloading`, `extracting`, `validating`, `success`, and `error`.
- **FR-015**: The onboarding error state MUST retain phase context and present actions for retrying current phase and restarting from re-download.
- **FR-016**: Authentication failures while requesting package metadata MUST be surfaced as key-invalid/expired guidance with an action to return to API key entry.
- **FR-017**: Network failures during package retrieval/download MUST surface retry actions without forcing restart of the entire onboarding process.
- **FR-018**: Extraction or validation failures MUST surface preparation-specific repair guidance and allow extraction retry and re-download paths.
- **FR-019**: The system MUST emit structured phase progress signals for both download and extraction, plus completion and error signals with correlation identifiers.
- **FR-020**: The system MUST emit a completion signal that includes installed version, app data directory, and resolved folder paths for `models`, `tts_models`, and `llm_models`.
- **FR-021**: The system MUST emit phase-specific structured error signals that include error classification and human-readable message.
- **FR-022**: Structured diagnostics MUST include phase boundaries and correlation identifiers sufficient to reconstruct install attempts.
- **FR-023**: The system MUST NOT log API key values in diagnostics.
- **FR-024**: The system MUST avoid persisting time-limited package access URLs beyond the active install session.
- **FR-025**: The existing API key onboarding screen and backend API contracts MUST remain unchanged.
- **FR-026**: The prompts package flow, if present, MUST remain separate and unaffected by this feature.
- **FR-027**: The system MUST provide automated verification coverage for secure extraction, extraction mapping correctness, missing-folder validation failures, metadata/download flow behavior, onboarding state transitions, and error-action mapping.
- **FR-028**: The system MUST treat the package version returned by package metadata as authoritative for installation and completion reporting, even when it differs from any client-provided version hint.
- **FR-029**: If package-file cleanup deletion fails after successful extraction and validation, the system MUST continue onboarding success without user-facing failure messaging and MUST record structured diagnostics for the cleanup failure.
- **FR-030**: The system MUST enforce a bounded retry budget per phase (`downloading`, `extracting`, `validating`); once exhausted, recovery MUST require explicit re-download restart.

### Key Entities _(include if feature involves data)_

- **ModelBundleMetadata**: Package descriptor returned by the authenticated package-metadata service contract, including downloadable package URL and package version.
- **ModelBundleInstallAttempt**: One onboarding attempt with correlation identifier, requested version, phase timestamps, and terminal outcome.
- **InstallProgressSignal**: Structured progress payload containing phase and best-effort counters (download bytes or extraction progress details).
- **InstallErrorSignal**: Structured failure payload with phase, normalized error code/classification, message, correlation identifier, and optional details.
- **InstalledModelFolders**: Validated folder set rooted at app data containing `models`, `tts_models`, and `llm_models`.

### Assumptions

- The existing onboarding flow already enforces API key completion before model installation begins.
- The existing package-metadata service contract continues returning one package URL and version per authorized request.
- The bundle archive structure keeps `models/`, `tts_models/`, and `llm_models/` as top-level folders.
- Existing app behavior that discovers models from app data folders remains unchanged and compatible with these folder locations.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: In fresh-install validation runs with a valid key and available network, at least 95% of attempts complete onboarding model setup in a single bundle flow without manual intervention.
- **SC-002**: In successful attempts, 100% produce app data root folders `models`, `tts_models`, and `llm_models` with non-empty content and proceed to the next onboarding step.
- **SC-003**: In simulated download interruption tests, 100% of failed attempts expose a retry path and remove unusable partial package data before retry.
- **SC-004**: In simulated extraction failure tests, 100% of failed attempts present phase-specific repair actions and allow either extraction retry or re-download restart.
- **SC-005**: In security validation checks, 0 diagnostic records contain API key values and 100% of malicious archive path traversal entries are blocked from writing outside app data.
- **SC-006**: In diagnostic validation runs, 100% of install attempts emit phase progress plus terminal success/error signals with correlation identifiers sufficient to trace the attempt lifecycle.
