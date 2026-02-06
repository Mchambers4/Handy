# Feature Specification: Local Notes with Ghost Typeahead

**Feature Branch**: `003-local-notes-ghost-typeahead`  
**Created**: February 6, 2026  
**Status**: Draft  
**Input**: User description: "Local Notes (Plain Text) + Mocked Inline Typeahead (Ghost Text)"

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

### User Story 1 - Fast Local Note Capture (Priority: P1)

As a user, I can create a new note and immediately start typing into a plain-text editor that feels responsive and stable.

**Why this priority**: This is the core value of the feature and must work before any enhancements matter.

**Independent Test**: Can be fully tested by creating a note, typing content, closing the app, and reopening to confirm the note persists.

**Acceptance Scenarios**:

1. **Given** the app is open, **When** I create a new note and type content, **Then** the text appears immediately with word wrap and line breaks.
2. **Given** I have typed content into a note, **When** I close and reopen the app, **Then** the note content is still present and editable.

---

### User Story 2 - Notes List Management (Priority: P2)

As a user, I can see my notes in a list, select one to edit, and delete notes I no longer need.

**Why this priority**: Managing multiple notes is essential once the user has more than a single note.

**Independent Test**: Can be fully tested by creating multiple notes, observing list order, selecting notes, and deleting one.

**Acceptance Scenarios**:

1. **Given** multiple notes exist, **When** I view the notes list, **Then** notes are ordered by most recently updated.
2. **Given** I delete a note, **When** I return to the notes list, **Then** the deleted note is no longer shown.

---

### User Story 3 - Inline Ghost Suggestions (Priority: P3)

As a user, I occasionally see an inline dim suggestion at the text cursor that I can accept with Tab or dismiss with Esc.

**Why this priority**: The suggestion UX shapes the final experience but is not required for basic note-taking.

**Independent Test**: Can be fully tested by typing into the editor until a suggestion appears, accepting it, and dismissing it.

**Acceptance Scenarios**:

1. **Given** my text cursor is at the end of a word or line, **When** a suggestion appears, **Then** the suggestion is shown inline as dim text after the cursor.
2. **Given** a suggestion is visible, **When** I press Tab, **Then** the suggestion is inserted into the note as a single undoable step.
3. **Given** a suggestion is visible, **When** I press Esc or move the text cursor, **Then** the suggestion disappears without changing the note text.

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

- Autosave fails due to a local storage error and must keep the note marked as unsaved until a later retry succeeds.
- The user switches notes or closes the app while there are unsaved edits.
- Text is highlighted, so suggestions must not display.
- Text composition mode is active, so suggestions must be suppressed until composition ends.
- The note body is empty or contains only whitespace.
- Long lines that wrap across the viewport should still show the caret and ghost text at the expected position.

## Clarifications

### Session 2026-02-06

- Q: Should note deletion be soft or hard in this stage? → A: Soft delete (set deleted_at), exclude from list, no restore UI in this stage.
- Q: When should ghost suggestions appear relative to cursor position? → A: Only when the text cursor is at the end of a word or end of line.
- Q: How should autosave status be shown in the UI? → A: Show a subtle, transient indicator only while saving.
- Q: What should the mock suggestion source use? → A: A small, fixed dictionary keyed by the last word prefix.
- Q: What autosave debounce window should we use? → A: 400 ms.

## Requirements _(mandatory)_

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: System MUST allow users to create, open, edit, and delete notes within the app.
- **FR-002**: System MUST persist notes locally so they remain available after the app is closed and reopened.
- **FR-003**: System MUST store each note with a unique identifier, body text, creation time, last updated time, and optional title.
- **FR-004**: System MUST present notes in a list ordered by most recently updated.
- **FR-005**: System MUST provide a plain-text editor with line breaks, word wrap, and stable caret/selection behavior.
- **FR-006**: System MUST autosave note edits in the background using a debounce window and save immediately on note switch or editor blur.
- **FR-019**: System MUST debounce autosave at 400 ms after the last edit.
- **FR-007**: System MUST keep typing responsive during autosave and expose a saving status state that can be shown to the user.
- **FR-017**: System MUST show a subtle, transient saving indicator only while a save is in progress, then hide it after completion.
- **FR-008**: System MUST generate inline suggestions locally without any network calls.
- **FR-009**: System MUST only display suggestions when no text is selected and the text cursor is at the end of a word or end of line.
- **FR-010**: System MUST hide suggestions while the user is in text composition mode.
- **FR-011**: System MUST clear suggestions on cursor movement, selection changes, or text edits unless a new suggestion is recomputed.
- **FR-012**: System MUST allow users to accept a suggestion with Tab, inserting it at the text cursor, and dismiss it with Esc.
- **FR-013**: System MUST treat accepting a suggestion as a single undoable edit.
- **FR-014**: System MUST use a deterministic, fast mock suggestion source that supports debounce and stale-response protection.
- **FR-018**: System MUST base mock suggestions on a small fixed dictionary keyed by the last word prefix.
- **FR-015**: System MUST handle save failures by keeping unsaved changes marked and retrying on subsequent edits.
- **FR-016**: System MUST implement note deletion as a soft delete by setting deleted_at and excluding deleted notes from the list; restoration is out of scope for this stage.

### Key Entities _(include if feature involves data)_

- **Note**: A plain-text note with attributes for id, optional title, body, created time, updated time, and optional deleted time.
- **Suggestion**: A transient inline completion tied to a note, text cursor position, and suggestion text.

## Success Criteria _(mandatory)_

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: Users can create a new note and begin typing within 2 seconds of opening the notes view.
- **SC-002**: 95% of autosave operations complete within 1 second after the user stops typing.
- **SC-003**: In a 50-edit session, users experience zero lost edits after closing and reopening the app.
- **SC-004**: 90% of users can accept and undo a ghost suggestion successfully on the first try in usability testing.

## Out of Scope

- Transcript selection or transcript-aware memory.
- Any on-device or remote language model processing.
- Network-based sync, collaboration, or sharing.
- Rich text formatting beyond plain text with line breaks.

## Assumptions

- The app is single-user and operates entirely offline for this feature.
- Local storage is available and writable on the user's device.
- Note titles may be empty and derived later without blocking this release.

## Dependencies

- A local data store is available and accessible for note persistence.
- The app can detect text cursor position, selection state, and text composition state.
