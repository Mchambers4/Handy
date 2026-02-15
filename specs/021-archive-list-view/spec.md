# Feature Specification: Archives (No Deletion) + Archive List View

**Feature Branch**: `021-archive-list-view`  
**Created**: 2026-02-14  
**Status**: Draft  
**Input**: User description: "Add an Archive feature that replaces deletion and provides an Archive list view in the UI, with pagination and unarchive, without implementing audit log export yet."

## Clarifications

### Session 2026-02-14

- Q: What deterministic tie-breaker should Archive pagination use when multiple transcripts share the same `archived_at` value? → A: Sort by `archived_at DESC, updated_at DESC`.
- Q: Should this feature add a new "Include archived" control in History? → A: No new History toggle; Archive view is the explicit archived surface for this feature.
- Q: What search behavior should Archive use for MVP? → A: Case-sensitive search on full transcript text.
- Q: Should Archive pagination allow page-size selection in this feature? → A: No; fixed page size of 50.

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Archive instead of delete (Priority: P1)

As a BP Notes user, I can archive a transcript from normal history workflows so that it is retained locally but removed from default history results.

**Why this priority**: Replacing deletion is the core product behavior change and policy requirement; without it, the feature objective is not met.

**Independent Test**: Can be fully tested by taking an existing transcript, using the archive action in place of delete, and verifying it no longer appears in default history while still existing in storage.

**Acceptance Scenarios**:

1. **Given** a transcript appears in default History, **When** the user chooses Archive, **Then** the transcript is marked archived and is removed from default History immediately.
2. **Given** a transcript is archived, **When** processing for that transcript later completes, **Then** the transcript remains archived and does not reappear in default History.
3. **Given** a user repeats Archive on an already archived transcript, **When** the operation is submitted again, **Then** the result is idempotent and no duplicate state changes occur.

---

### User Story 2 - Browse archived transcripts (Priority: P2)

As a BP Notes user, I can open a top-level Archive view and browse archived transcripts in pages so I can find retained items without overloading the interface.

**Why this priority**: Discoverability and recoverability of archived content are essential for usability once delete is removed.

**Independent Test**: Can be tested by navigating to Archive from top-level navigation and verifying list rendering, ordering, search behavior, empty state behavior, and page controls.

**Acceptance Scenarios**:

1. **Given** archived transcripts exist, **When** the user opens Archive, **Then** the app shows a paginated list sorted by most recently archived first.
2. **Given** more than one page of archived transcripts, **When** the user uses next/previous controls, **Then** the app loads the requested page with stable ordering and no duplicate rows across adjacent pages.
3. **Given** archived transcripts exist, **When** the user enters a search query, **Then** the Archive view filters results to matching archived transcripts.
4. **Given** no archived transcripts exist, **When** the user opens Archive, **Then** the app shows an empty-state message and an action to return to History.

---

### User Story 3 - Unarchive to restore history visibility (Priority: P3)

As a BP Notes user, I can unarchive an item from Archive so it returns to default History and is removed from Archive results.

**Why this priority**: Recovery flow ensures archiving is reversible and preserves user confidence in the no-deletion model.

**Independent Test**: Can be tested by unarchiving an archived transcript and verifying synchronized list updates across Archive and History.

**Acceptance Scenarios**:

1. **Given** a transcript is listed in Archive, **When** the user selects Unarchive, **Then** it is removed from Archive results and appears again in default History.
2. **Given** a user repeats Unarchive on a transcript that is already unarchived, **When** the operation is submitted again, **Then** the result is idempotent and no crash or invalid state occurs.
3. **Given** Archive or Unarchive is triggered for a missing transcript ID, **When** the operation is processed, **Then** the user receives a clear error and the UI remains stable.

### Edge Cases

- Archive action is triggered while transcript processing is active; archived state persists through completion and does not auto-revert.
- Rapid repeated archive/unarchive clicks occur due to latency; operations remain idempotent and final state reflects the last successful action.
- Multiple transcripts share the same `archived_at` timestamp; ordering remains deterministic using `updated_at DESC` tie-breaking.
- Archive list query references a page offset beyond available results; system returns an empty page response without error.
- Search query is empty, whitespace-only, or has no matches; list behavior remains predictable and user feedback is clear.
- Existing installations upgrade with transcripts that have no archive value yet; all existing transcripts remain visible in History by default after migration.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: System MUST remove transcript deletion as a user-facing action and replace it with Archive in all transcript management flows.
- **FR-002**: System MUST provide a top-level navigation item labeled Archive.
- **FR-003**: System MUST allow users to archive a transcript from history-related surfaces.
- **FR-004**: System MUST represent archived state on each transcript using a nullable archive timestamp where null means not archived.
- **FR-005**: System MUST preserve archived transcripts in local storage and exclude them from default History listings.
- **FR-006**: System MUST allow users to unarchive an archived transcript.
- **FR-007**: System MUST return unarchived transcripts to default History visibility immediately after successful unarchive.
- **FR-008**: System MUST provide an Archive list view showing archived transcripts with row-level Unarchive action.
- **FR-009**: System MUST support pagination in Archive view with fixed page size 50 and next/previous controls, without a user-selectable page-size control.
- **FR-010**: System MUST sort Archive view by `archived_at DESC, updated_at DESC` by default.
- **FR-011**: System MUST provide case-sensitive search in Archive view over full transcript text fields to filter archived transcripts by user-entered query.
- **FR-012**: System MUST display for each Archive row a primary label (title or first-line snippet, with timestamp fallback) and a secondary line containing date/time plus existing context fields when available.
- **FR-013**: System MUST provide an empty state in Archive view when no archived transcripts exist, including an action to navigate to History.
- **FR-014**: System MUST expose archive, unarchive, and archived-list commands through the backend command layer and keep history-list behavior excluding archived by default.
- **FR-015**: System MUST keep History default behavior excluding archived transcripts and MUST NOT add a new user-facing "Include archived" control as part of this feature.
- **FR-016**: System MUST include storage migration(s) that add archive-related fields and required query indexes without data loss for existing transcripts.
- **FR-017**: System MUST ensure archive and unarchive operations are idempotent.
- **FR-018**: System MUST return a clear, non-crashing error response for archive/unarchive requests targeting missing transcript IDs.
- **FR-019**: System MUST refresh or invalidate affected History and Archive lists when archive state changes so UI reflects changes promptly.
- **FR-020**: System MUST load paged Archive results without rendering the entire archived dataset at once and must show a loading state while a page is being fetched.
- **FR-021**: System MUST keep existing cloud-sync behavior unchanged for this feature.
- **FR-022**: System MUST NOT introduce audit-log export behavior in this feature scope.

### Key Entities _(include if feature involves data)_

- **Transcript**: A locally stored captured transcription record with identifiers, content fields, creation/update timestamps, processing status, and archival state (`archived_at` nullable timestamp).
- **Archive List Query**: User-provided listing parameters for archived transcripts, including page limit, page offset, optional text query, and optional date boundaries.
- **Archive List Result**: A paginated set of archived transcript summaries plus pagination metadata needed for next/previous navigation.

### Assumptions

- Existing transcript data already includes a stable identifier and creation timestamp.
- Existing history sorting behavior remains unchanged except for default exclusion of archived items.
- If transcript detail/open behavior already exists, Archive rows may expose Open; if no detail view exists, Open is omitted without blocking MVP.
- Search matching behavior follows current app conventions for history filtering (case handling and fields searched).
- Date-range filtering in Archive is optional for MVP and may be deferred without blocking acceptance criteria.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: 100% of transcript-removal actions in the product surface Archive terminology and no Delete action is available to end users.
- **SC-002**: In 95% of archive actions, the archived transcript is removed from default History and reflected in UI within 1 second of operation completion.
- **SC-003**: In 95% of unarchive actions, the transcript reappears in default History and is removed from Archive view within 1 second of operation completion.
- **SC-004**: Archive view can load and navigate through at least 5,000 archived transcripts using pagination while keeping each page interaction responsive (first visible results in under 2 seconds on supported desktop environments).
- **SC-005**: Migration success rate is 100% across fresh installs and upgrade paths in test environments, with zero transcript data loss.
- **SC-006**: Across repeated reloads with unchanged data, page boundaries and row ordering in Archive remain stable for the same query and pagination inputs.
