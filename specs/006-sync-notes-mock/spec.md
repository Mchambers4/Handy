# Feature Specification: Notes Sync to Mock Server

**Feature Branch**: `006-sync-notes-mock`  
**Created**: 2026-02-07  
**Status**: Draft  
**Input**: User description: "Let's sync our notes to our mock server like we're syncing our history"

## Clarifications

### Session 2026-02-07

- Q: Should notes sync reuse the existing history sync configuration (same enable toggle and mock endpoint), or have a separate notes-specific sync toggle? → A: Reuse history sync settings (single toggle and endpoint for both history + notes).
- Q: Should notes sync follow the same cadence and retry policy as history sync? → A: Yes, reuse history sync interval + backoff policy.
- Q: Which note metadata must be included in each sync request? → A: Note id, created/updated timestamps, title (if any), deleted_at (if any).
- Q: Where should note sync status be displayed? → A: Notes list only.

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Notes Auto-Sync to Mock Server (Priority: P1)

As a user, my notes are automatically synced to the mock server so I can trust that my notes are backed up during development and testing.

**Why this priority**: Automatic sync is the core value of the feature; without it, the mock server integration provides no user-visible benefit.

**Independent Test**: Can be fully tested by creating a note, waiting for the sync cycle, and confirming the mock server receives the note data.

**Acceptance Scenarios**:

1. **Given** sync is enabled and a new note exists, **When** the next sync cycle runs, **Then** the note is sent to the mock server and marked as synced.
2. **Given** sync is enabled and a note is edited, **When** the next sync cycle runs, **Then** the latest note content is sent and the note remains marked as synced.

---

### User Story 2 - See Note Sync Status (Priority: P2)

As a user, I can see whether each note is pending, synced, or failed so I can understand what is backed up.

**Why this priority**: Clear visibility builds confidence and makes troubleshooting possible when sync fails.

**Independent Test**: Can be fully tested by populating notes with each status and verifying the UI indicators update correctly.

**Acceptance Scenarios**:

1. **Given** notes have mixed sync states, **When** I view the notes list, **Then** each note shows the correct sync status indicator.
2. **Given** a sync attempt completes, **When** I keep the notes view open, **Then** the note status updates without restarting the app.

---

### User Story 3 - Retry Failed Note Sync (Priority: P3)

As a user, failed note syncs retry automatically and can be manually retried so temporary issues do not block backups.

**Why this priority**: Sync reliability must be resilient to temporary failures and user intervention should be available.

**Independent Test**: Can be fully tested by forcing the mock server to fail, confirming a failed status, then retrying and observing recovery.

**Acceptance Scenarios**:

1. **Given** a note sync fails, **When** automatic retry occurs, **Then** the system attempts sync again using the configured retry policy.
2. **Given** a note is in failed state, **When** I trigger a manual retry, **Then** a new sync attempt is made and status updates based on the result.

---

### Edge Cases

- Sync is disabled or unconfigured while notes are visible.
- The mock server is unreachable or returns errors intermittently.
- A note is edited while a sync attempt is pending or in progress.
- A note is deleted before a pending sync completes.
- Multiple notes are queued for sync at the same time.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: System MUST sync notes to the configured mock server when the shared history sync setting is enabled.
- **FR-002**: System MUST include the full note content plus note id, created/updated timestamps, title (if any), and deleted_at (if any) in each sync request.
- **FR-003**: System MUST track a per-note sync status with at least: pending, synced, failed, and disabled/unconfigured.
- **FR-004**: System MUST attempt sync for pending or failed notes on app start and on the same periodic interval used for history sync when sync is enabled.
- **FR-005**: Users MUST be able to trigger a manual sync retry for failed notes.
- **FR-006**: System MUST retry failed sync attempts automatically using the same backoff policy and attempt cap as history sync.
- **FR-007**: The notes list MUST update sync status indicators without requiring an app restart.
- **FR-008**: When sync is disabled or unconfigured, the system MUST not attempt sync and MUST show a disabled/unconfigured status.
- **FR-009**: Existing notes MUST remain intact when sync metadata is introduced.
- **FR-010**: The system MUST process note sync attempts sequentially, one note at a time.
- **FR-011**: If a note changes after a failed or pending sync, the next successful sync MUST send the latest version.
- **FR-012**: The system MUST record the last sync time, attempt count, and last error for troubleshooting (not necessarily shown to users).

### Key Entities _(include if feature involves data)_

- **Note**: A user-authored text item with an id, content, timestamps, and optional title.
- **Note Sync Status**: The current sync state of a note (pending, synced, failed, disabled/unconfigured).
- **Sync Attempt**: A record of a sync try for a note, including time, outcome, attempt count, and optional error details.

## Assumptions

- Notes sync uses a mock server only; a real server integration is out of scope for this feature.
- Authentication and authorization are not required for mock sync.
- Conflict resolution follows a last-write-wins approach based on the latest local note state.
- Deleted notes are not synced after deletion; deletion sync is out of scope.

## Dependencies

- The notes feature exists with stable note identifiers and edit timestamps.
- A mock sync endpoint is available for development and testing.
- Notes sync uses the same enable toggle and endpoint configuration as history sync.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: 95% of new notes are marked as synced within 2 minutes of creation when sync is enabled and the mock server is available.
- **SC-002**: 100% of notes display a sync status indicator within 1 second of the notes list rendering.
- **SC-003**: Sync status updates appear in the UI within 2 seconds of a sync attempt completing, without restarting the app.
- **SC-004**: In tests with intermittent mock server failures, at least 90% of failed notes successfully sync within 15 minutes via retries.
