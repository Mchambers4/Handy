# Feature Specification: AI Prompt Settings

**Feature Branch**: `009-ai-prompt-settings`  
**Created**: 2026-02-08  
**Status**: Draft  
**Input**: User description: "ai prompt settings. In our debug UI surface, we need to have the prompts used for our Q&A and the one used for report generation to be easily editable. Add entries for both of those and make the pipeline use the user specified prompts. We need to persist them locally."

## Clarifications

### Session 2026-02-08

- Q: Should prompts be global or scoped? → A: Global prompts shared across all models and sessions on this device.
- Q: Should there be reset actions for prompts? → A: No reset action; users manually edit prompts back to desired values.
- Q: What max length should each prompt allow? → A: 8,000 characters per prompt.
- Q: Should prompt changes keep a version history? → A: No version history; only the latest saved prompt is stored.
- Q: Should access to editing prompts require auth? → A: No auth.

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

### User Story 1 - Edit Prompts in Debug UI (Priority: P1)

As a team member using the debug UI, I want to edit the Q and A prompt and the report generation prompt so I can quickly adjust model behavior during testing.

**Why this priority**: This enables fast iteration on prompt quality without code changes, which is the main user value.

**Independent Test**: Can be fully tested by editing both prompts in the debug UI and verifying the saved values appear immediately.

**Acceptance Scenarios**:

1. **Given** the debug UI is open with existing prompt values, **When** I update the Q and A prompt and save, **Then** the updated value is shown as the current saved prompt.
2. **Given** the debug UI is open with existing prompt values, **When** I update the report generation prompt and save, **Then** the updated value is shown as the current saved prompt.

---

### User Story 2 - Use Updated Prompts in Pipelines (Priority: P2)

As a team member, I want Q and A requests and report generation to use the prompts I saved so that prompt changes immediately affect outputs.

**Why this priority**: The feature is incomplete unless the pipelines actually use the edited prompts.

**Independent Test**: Can be fully tested by saving a distinct prompt and verifying the next Q and A request and report generation reflect it.

**Acceptance Scenarios**:

1. **Given** a custom Q and A prompt is saved, **When** I run a Q and A request, **Then** the request uses the saved prompt.
2. **Given** a custom report prompt is saved, **When** I generate a report, **Then** the report uses the saved prompt.

---

### User Story 3 - Persist Prompt Settings (Priority: P3)

As a team member, I want my prompt edits to persist locally so they are still available after restarting the app.

**Why this priority**: Persistence avoids rework and makes the feature reliable across sessions.

**Independent Test**: Can be fully tested by saving prompts, restarting the app, and confirming the saved values are restored.

**Acceptance Scenarios**:

1. **Given** custom prompts are saved, **When** I restart the app and open the debug UI, **Then** the saved prompts are prefilled.

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

- What happens when a user attempts to save an empty prompt?
- How does the system handle a prompt longer than 8,000 characters?
- What happens when local persistence is unavailable or fails during save?

## Requirements _(mandatory)_

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: The debug UI MUST display two editable entries: one for the Q and A prompt and one for the report generation prompt.
- **FR-002**: Users MUST be able to edit and save each prompt independently within the debug UI.
- **FR-003**: The Q and A pipeline MUST use the most recently saved Q and A prompt for new Q and A requests.
- **FR-004**: The report generation pipeline MUST use the most recently saved report prompt for new reports.
- **FR-005**: The system MUST persist both prompt values locally and restore them on app startup.
- **FR-005a**: Prompt values MUST be global (one Q and A prompt and one report prompt) across all models and sessions on the device.
- **FR-006**: If a user attempts to save an empty prompt, the system MUST reject the save and keep the last valid prompt value.
- **FR-007**: The debug UI MUST display a clear error message when a prompt save fails.
- **FR-008**: The debug UI MUST NOT provide reset actions; prompt changes are manual edits only.
- **FR-009**: The system MUST enforce a maximum length of 8,000 characters per prompt and reject saves that exceed it.
- **FR-010**: The system MUST store only the latest saved prompt value with no version history.
- **FR-011**: Editing prompt values in the debug UI MUST NOT require authentication.

### Key Entities _(include if feature involves data)_

- **Prompt Setting**: A locally stored, global record with prompt type (Q and A or report), prompt content, and last updated timestamp.
- **Prompt Defaults**: The baseline prompt values used before any user edits.

### Assumptions

- The debug UI already has a settings surface where additional entries can be added without changing user roles or permissions.
- Local persistence uses the same storage mechanism as other user settings.

## Success Criteria _(mandatory)_

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: Users can update both prompts in the debug UI in under 2 minutes without assistance.
- **SC-002**: 100% of Q and A requests after a save use the updated Q and A prompt.
- **SC-003**: 100% of report generations after a save use the updated report prompt.
- **SC-004**: 100% of saved prompts persist across app restarts over a 7-day period.
