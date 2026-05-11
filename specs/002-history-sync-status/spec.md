# Feature Specification: Transcript History Sync Status

**Feature Branch**: `002-history-sync-status`  
**Created**: 2026-02-06  
**Status**: Draft  
**Input**: User description: "Transcript History Sync Status (mock + real endpoint toggle)"

## Clarifications

### Session 2026-02-06

- Q: Automatic sync timing → A: Auto-sync runs on app start and on a periodic interval (plus manual trigger).
- Q: Retry policy for failed entries → A: Retry with exponential backoff and a max attempt cap.
- Q: Failure visibility in UI → A: Dot only; error details are not exposed in UI.
- Q: Payload scope for sync → A: Full transcript text plus metadata.
- Q: Sync concurrency / rate limiting → A: Strictly sequential (one at a time).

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

### User Story 1 - See Sync Status in History (Priority: P1)

As a user, I can see whether each transcript in History is synced, failed, or pending so I can trust what is backed up.

**Why this priority**: Visibility of sync state is the core user value and must be present for the feature to be useful.

**Independent Test**: Can be fully tested by loading History with entries in each status and verifying the indicator and label mapping.

**Acceptance Scenarios**:

1. **Given** History entries with synced, failed, and pending statuses, **When** I view the History list, **Then** each entry shows the correct color-coded indicator.
2. **Given** sync is disabled or unconfigured, **When** I view the History list, **Then** entries show the neutral pending/unconfigured indicator.

---

### User Story 2 - Status Updates After Sync (Priority: P2)

As a user, I see the indicator update when sync attempts succeed or fail without restarting the app.

**Why this priority**: Users need timely feedback when sync completes or fails to know whether to retry later.

**Independent Test**: Can be fully tested by triggering a sync attempt for a pending entry and confirming the indicator updates in the open History view.

**Acceptance Scenarios**:

1. **Given** a pending or failed entry, **When** a sync attempt completes, **Then** the entry status updates in the History list without a restart.

---

### User Story 3 - Switch Mocked vs Real Sync (Priority: P3)

As a developer, I can switch between mocked sync and a real endpoint without changing the UI so I can test behavior during development.

**Why this priority**: This enables testing and staged rollout without affecting users or UI behavior.

**Independent Test**: Can be tested by toggling configuration and verifying the sync results follow the selected mode.

**Acceptance Scenarios**:

1. **Given** mocked sync is enabled, **When** a sync attempt is triggered, **Then** results follow the mock behavior.
2. **Given** real sync is enabled with a valid endpoint, **When** a sync attempt is triggered, **Then** results follow the endpoint response.

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

- Sync is disabled or missing configuration while History is visible.
- Endpoint is unreachable or returns an error for some entries but not others.
- Multiple sync attempts happen in quick succession for the same entry.
- History entries created before the feature is enabled.

## Requirements _(mandatory)_

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: System MUST display a sync status indicator for every History entry.
- **FR-002**: System MUST support at least three status states: synced, failed, and pending/unconfigured.
- **FR-003**: System MUST persist sync status, sync attempt count, last sync time, and last sync error per entry.
- **FR-004**: System MUST attempt sync for entries in pending or failed state when sync is enabled, including on app start and on a periodic interval.
- **FR-011**: System MUST retry failed sync attempts with exponential backoff and a capped number of attempts.
- **FR-005**: Users MUST be able to trigger a manual sync attempt.
- **FR-006**: On successful sync, the system MUST mark the entry as synced, record the sync time, and clear the last error.
- **FR-007**: On failed sync, the system MUST mark the entry as failed, increment the attempt count, and store the error.
- **FR-008**: The History view MUST update status indicators without requiring an app restart.
- **FR-012**: The History view MUST show only the status indicator without error text in the UI.
- **FR-009**: The system MUST allow configuration to enable or disable sync and to select mocked vs real endpoint behavior.
- **FR-010**: Existing History data MUST be preserved when the new sync fields are introduced.
- **FR-013**: Sync payloads MUST include full transcript text along with entry metadata.
- **FR-014**: The system MUST process sync attempts sequentially, one entry at a time.

### Key Entities _(include if feature involves data)_

- **History Entry**: A transcript record shown in History with metadata such as creation time, title/summary, and sync attributes.
- **Sync Status**: The current state of a History entry's sync (synced, failed, pending/unconfigured).
- **Sync Attempt**: A record of a sync try for an entry, including time, outcome, and optional error details.

## Assumptions

- Authentication and authorization are out of scope for this feature.
- Sync attempts can be retried later without user-visible conflicts.
- The system uses a stable entry identifier locally to associate sync results with History entries.

## Success Criteria _(mandatory)_

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: 100% of History entries display a sync indicator within 1 second of the History list rendering.
- **SC-002**: When a sync attempt completes, the corresponding History entry status updates in the UI within 2 seconds without an app restart.
- **SC-003**: 100% of failed sync attempts record an error message visible to diagnostics or logs.
- **SC-004**: Existing History data remains accessible after upgrade with zero data loss in migration verification tests.
