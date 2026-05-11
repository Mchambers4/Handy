# Feature Specification: Officer Review & Finalize Workflow

**Feature Branch**: `025-officer-review-finalize`  
**Created**: 2026-02-28  
**Status**: Draft  
**Input**: User description: "Implement officer Review & Finalize workflow improvements for the Recordings detail screen, including versioned reports, safe update/finalize flows, and pass-on submission plumbing."

## Clarifications

### Session 2026-02-28

- Q: How should finalize behave for version history safety? → A: Finalize always creates a NEW `final` version cloned from the selected/latest draft.
- Q: How should current report version be determined? → A: Do not store a pointer; derive current as max `version_number` per history entry.
- Q: How should manual draft persistence work? → A: No autosave; require explicit `Save Draft` to create a NEW manual version.
- Q: How should versions be ordered in the selector? → A: List versions newest to oldest (`Version N` down to `Version 1`).
- Q: When is pass-on resend allowed? → A: Allow resend only in terminal non-queued states (for example, failed or cancelled); never while queued.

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

### User Story 1 - Create, edit, and finalize report safely (Priority: P1)

As an officer reviewing a completed recording on desktop, I can read transcript and follow-up Q&A, update or manually edit a draft report, and finalize it without losing prior work.

**Why this priority**: This is the core operational workflow and directly prevents accidental loss of officer-authored content.

**Independent Test**: Complete one review session where a draft is generated, manually edited, saved as a new version, and finalized; verify prior versions remain intact and selectable.

**Acceptance Scenarios**:

1. **Given** a recording with transcript and Q&A, **When** the officer opens Review, **Then** the screen presents sections in order: Transcript, Follow-Up Q&A, and Draft Report.
2. **Given** a draft report is manually edited, **When** the officer saves or finalizes, **Then** the system creates a new version and does not overwrite older versions.
3. **Given** a finalized version exists, **When** it is selected, **Then** the content is read-only and cannot be edited in place.

---

### User Story 2 - Regenerate without clobbering edits (Priority: P2)

As an officer, I can ask follow-up questions and update the draft with newly generated content while preserving all previously edited report versions.

**Why this priority**: Officers must be able to refine reports iteratively without risking overwrite of human-edited drafts.

**Independent Test**: Starting from a manually edited draft, run follow-up question flow and update draft flow multiple times; verify each update creates a new draft version and older versions remain unchanged.

**Acceptance Scenarios**:

1. **Given** an officer-edited draft exists, **When** the officer selects Update Draft, **Then** a new draft version is created and selected as current.
2. **Given** follow-up questions are generated, **When** the officer later updates the draft, **Then** the update is stored as a new version and no prior version is mutated.

---

### User Story 3 - Send finalized pass-on to downstream queue (Priority: P3)

As an officer, once a report is finalized I can send a pass-on request and receive clear queued status feedback.

**Why this priority**: Pass-on handoff is the operational completion step, but depends on finalization and version controls already working.

**Independent Test**: Finalize a report version and trigger Send Pass-On; verify action is enabled only for finalized reports, status updates to queued, and duplicate send is prevented during queued state.

**Acceptance Scenarios**:

1. **Given** no finalized version exists, **When** the officer views actions, **Then** Send Pass-On is disabled.
2. **Given** a finalized version is selected, **When** the officer sends pass-on, **Then** the system records a queued submission state and broadcasts status update for the recording.

---

### Edge Cases

- Officer has unsaved manual edits and selects Finalize Report: system preserves those edits by creating a new manual draft before creating/marking final output.
- Officer selects an older version and chooses editable mode: system creates a new editable copy instead of changing the historical version.
- Officer attempts Send Pass-On repeatedly while current submission is queued: duplicate submissions are blocked until status changes.
- No prior report versions exist: first generated or saved draft starts at version number 1 for that recording history entry.
- Multiple report updates happen rapidly for the same recording: version numbers remain unique and strictly increasing per recording history entry.
- Officer copies report text while viewing a final version: copy actions use the selected version and include requested scope (report-only or report with transcript and Q&A).

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: The system MUST present the review content in this order: transcript, follow-up Q&A, then draft report editor/view.
- **FR-002**: The system MUST update officer-facing labels to: Ask Follow-Up Questions, Update Draft, Copy for RMS, Copy Full Report (with Q&A), and status text All required details appear complete.
- **FR-003**: The system MUST provide a prominent Send Pass-On action in the report workflow once a finalized report exists.
- **FR-004**: The system MUST store report content as versioned records linked to a recording history entry, with each version having unique version number within that history entry.
- **FR-005**: The system MUST support report version states for draft and final.
- **FR-006**: The system MUST capture report source classification for generated, manual, and mixed-origin drafts.
- **FR-007**: Any generated report creation or regeneration action MUST create a new draft version and set it as current selection.
- **FR-008**: Any manual save action from editable draft content MUST create a new manual draft version and clear local unsaved state.
- **FR-008a**: The system MUST provide an explicit Save Draft action and MUST NOT create persisted manual versions via background autosave.
- **FR-009**: The system MUST NOT mutate content of previously saved report versions.
- **FR-010**: Finalize Report MUST create a NEW finalized report version cloned from the selected (or latest current) draft, suitable for audit history, and must leave source and prior draft versions intact.
- **FR-011**: Final report versions MUST be read-only in the review interface.
- **FR-012**: Selecting an existing version MUST load it in read-only mode by default.
- **FR-013**: The system MUST provide a Make Editable Copy action that creates a new editable draft based on the selected historical version.
- **FR-014**: Copy for RMS MUST copy only the currently selected report version text.
- **FR-015**: Copy Full Report (with Q&A) MUST copy transcript, follow-up Q&A, and currently selected report version content as one payload.
- **FR-016**: Send Pass-On MUST be enabled only when a finalized report version is available for the history entry.
- **FR-017**: Send Pass-On MUST submit the selected finalized version reference and return a queued submission state from the local command workflow.
- **FR-018**: While pass-on state is queued for a history entry, the UI MUST prevent duplicate send attempts for that same entry.
- **FR-018a**: The UI MUST allow resubmission only when the latest pass-on status is a terminal non-queued state (for example, failed or cancelled).
- **FR-019**: The system MUST emit report-version update notifications scoped to the affected history entry whenever versions are created, finalized, or selected-current state changes.
- **FR-020**: The system MUST emit pass-on status notifications scoped to the affected history entry when pass-on submission is queued or status changes.
- **FR-021**: Report version listing MUST return versions in deterministic newest-first order by `version_number` (highest to lowest), with enough metadata for officers to distinguish Version N, status, and creation time.
- **FR-022**: Report version retrieval MUST return full content and metadata for an explicit selected version identifier.
- **FR-023**: The system MUST maintain per-history-entry version numbering that increments by 1 for each newly created version.
- **FR-024**: The system MUST NOT require a dedicated current-version pointer on history entries and MUST derive current selection as the highest `version_number` for the history entry.
- **FR-025**: The system MUST include automated verification for schema creation, per-entry version incrementing, finalize behavior producing final output, and list/get correctness including ordering and status.

### Key Entities _(include if feature involves data)_

- **HistoryEntry**: A completed recording review context that owns transcript, follow-up Q&A, and all associated report versions.
- **ReportVersion**: An immutable saved report snapshot with version number, status (draft/final), source type (generated/manual/hybrid), content, creation time, and manual-modified marker.
- **ReportVersionSummary**: A lightweight representation used in version lists, containing identifier, version number, status, and creation time for officer selection.
- **PassOnSubmission**: A submission attempt referencing a history entry and finalized report version with current status (including queued).

### Assumptions

- Existing recording detail functionality already provides transcript and follow-up Q&A content needed for the review flow.
- Existing draft-generation and follow-up-question generation capabilities can be invoked from this workflow without changing their core business purpose.
- Pass-on integration to external systems is not part of this phase; queued status is sufficient until downstream integration is implemented.
- Officer users operate as a single role for this screen; no additional role-based permission split is required for this feature.
- `version_number` is strictly monotonic per history entry and can be relied on as the canonical ordering for current-version derivation.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: In UAT review sessions, 95% of officers can complete the end-to-end flow (review, update/save, finalize, send pass-on) without leaving the Recordings detail screen.
- **SC-002**: In workflow validation runs, 100% of report regeneration and manual save actions create new versions with no previously saved version content changed.
- **SC-003**: In finalize-flow tests, 100% of finalized reports are non-editable in place and remain available in version history.
- **SC-004**: In pass-on workflow tests, Send Pass-On is disabled when no final exists and enabled when final exists in 100% of tested entries.
- **SC-005**: In pass-on duplicate-action tests, 100% of second send attempts are blocked while the first submission remains queued.
- **SC-006**: In copy-action validation, 100% of Copy for RMS and Copy Full Report (with Q&A) outputs match the currently selected version content and requested scope.
