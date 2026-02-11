# Feature Specification: Recordings Queue Review Surface

**Feature Branch**: `010-recordings-queue-hero`  
**Created**: 2026-02-08  
**Status**: Draft  
**Input**: User description: "Recordings page UI polish: transform into a queue-driven review surface with minimized navigation and a dominant 'next action' hero"

## Clarifications

### Session 2026-02-08

- Q: How is the highest-priority question determined for the hero? → A: Oldest unanswered question across all recordings (FIFO).
- Q: How should copy actions behave when narrative content is empty? → A: Hide copy actions and show a brief “No narrative yet” line.
- Q: What localization scope applies to new/updated UI text? → A: English only.
- Q: Which screen should be updated for this work? → A: The existing Recordings page (History settings), not the Inbox view, and keep current hero messaging copy unchanged.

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

### User Story 1 - See Next Required Action (Priority: P1)

As an officer opening the app to finish documentation, I immediately see whether any recording needs attention and what the single next action is.

**Why this priority**: This is the core moment of use; the page must instantly answer "what do I do next" with no scanning.

**Independent Test**: Open the Recordings page with at least one unanswered clarification and verify the hero states the top question and a single dominant action.

**Acceptance Scenarios**:

1. **Given** there is at least one recording with unanswered clarifications, **When** the Recordings page opens, **Then** the hero states that attention is required and shows the highest-priority question with a single primary action to answer it.
2. **Given** no recordings need clarification, **When** the Recordings page opens, **Then** the hero explicitly communicates completion and reassurance with no urgent action implied.

---

### User Story 2 - Review the Work Queue (Priority: P2)

As an officer, I can scan the recordings list as a work queue grouped by status so I know what still needs attention versus what is ready.

**Why this priority**: The list must reduce cognitive load and prevent missing items that require action.

**Independent Test**: Load a mix of recordings across states and verify grouping, labels, and ordering by status rather than time.

**Acceptance Scenarios**:

1. **Given** recordings in multiple states, **When** the list renders, **Then** items are grouped by state with clear labels that do not require opening a recording to understand its status.
2. **Given** all recordings are ready for review, **When** the list renders, **Then** there is no "needs attention" group and the ready group is the primary list.

---

### User Story 3 - Complete a Recording Review (Priority: P3)

As an officer, I open a recording and see a consistent, calm detail layout with transcript, Q&A, and draft narrative, then copy the final text and get confirmation.

**Why this priority**: The detail view is where completion happens; the structure must be predictable and reassuring.

**Independent Test**: Open any recording and verify the three labeled sections and copy actions with confirmation feedback.

**Acceptance Scenarios**:

1. **Given** a recording with follow-up questions, **When** the detail view opens, **Then** questions and answers appear as pairs and unanswered questions are labeled as "Not yet answered."
2. **Given** a recording with a draft narrative, **When** the officer copies the narrative or full report, **Then** a light confirmation is shown that the copy succeeded.

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

- No recordings exist in the list; the hero still communicates completion and provides clear reassurance.
- Multiple recordings have unanswered questions; the hero highlights the highest-priority question and the list still groups all needs-attention items.
- A recording has zero follow-up questions; the Q&A section clearly communicates that there are no outstanding clarifications.
- Copy actions are triggered when narrative content is empty; the UI prevents the action or communicates that there is nothing to copy.

## Requirements _(mandatory)_

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: The Recordings page MUST present a visually dominant hero panel that is the first element encountered.
- **FR-002**: When any recording has unanswered clarifications, the hero MUST state that attention is required and show the highest-priority question (oldest unanswered across all recordings) with a single primary action to answer it.
- **FR-003**: When no recordings need clarification, the hero MUST state completion and reassure the officer that reports are ready for review and copy.
- **FR-004**: The recordings list MUST be grouped by state at minimum into "Needs attention" and "Ready for review," with an optional "Earlier/archived" group when applicable.
- **FR-005**: Each recording item MUST display its current state without requiring the officer to open the recording.
- **FR-006**: The sidebar MUST be visually de-emphasized as a utility rail, keep Settings accessible, and avoid presenting debug actions in normal operation.
- **FR-007**: The recording detail view MUST present three clearly labeled sections in a consistent order: Transcript, Follow-up Q&A, Draft Narrative.
- **FR-008**: The Follow-up Q&A section MUST render questions and answers as structured pairs and label unanswered questions as "Not yet answered."
- **FR-009**: The detail view MUST provide visible copy actions for narrative and full report, and confirm successful copy with light feedback.
- **FR-010**: The page MUST minimize navigation choices so there is always one obvious next action at a time.
- **FR-011**: When narrative content is empty, the detail view MUST hide copy actions and show a brief "No narrative yet" indicator.
- **FR-012**: New or updated UI text for this feature MUST be English only.
- **FR-013**: Changes MUST be implemented on the existing Recordings page (History settings view) and MUST NOT rely on or resurrect the Inbox view.
- **FR-014**: Existing hero messaging copy on the Recordings page MUST remain unchanged.

### Assumptions

- "Needs attention" means a recording has at least one unanswered clarification question.
- "Earlier/archived" appears only when recordings are outside the active queue (for example, already finalized or explicitly archived).
- Officers access the page to finish documentation rather than to explore settings or features.

### Scope

**In scope**:

- Recordings page hero messaging and primary action emphasis.
- Queue-style grouping and status labeling in the recordings list.
- Recording detail layout for transcript, Q&A, and draft narrative.
- Copy actions and completion feedback messaging.
- Sidebar visual de-emphasis within the Recordings view.

**Out of scope**:

- Changes to transcription, model selection, or backend processing logic.
- New settings, permissions flows, or onboarding changes.
- Any work on the Inbox view or Inbox components.

### Dependencies

- No external dependencies identified for this UI-focused change.

### Key Entities

- **Recording**: A captured session that can be in a queue state and contains transcript, clarifications, and draft narrative.
- **Queue State**: The status used for grouping (needs attention, ready for review, earlier/archived).
- **Clarification Question**: A follow-up prompt with an answer that may be missing or completed.
- **Draft Narrative**: The output-ready text generated for copying into reports.
- **Copy Confirmation**: A lightweight acknowledgement that a copy action succeeded.

## Success Criteria _(mandatory)_

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: In usability tests, at least 90% of officers can identify the next required action within 5 seconds of opening the Recordings page.
- **SC-002**: At least 95% of sessions with unanswered clarifications show the hero indicating attention required and the highest-priority question.
- **SC-003**: At least 90% of officers can complete the review flow (answer questions and copy narrative) without navigating to other screens.
- **SC-004**: When no items need attention, 100% of sessions display a completion message that testers interpret as safe to close the app.
