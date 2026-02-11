# Feature Specification: Build Flag for Internal LLM

**Feature Branch**: `013-build-flag-disable`  
**Created**: February 11, 2026  
**Status**: Draft  
**Input**: User description: "Disable internal local LLM building and processing when a build flag is enabled, and ensure internal processing only runs when the Internal option is selected."

## Clarifications

### Session 2026-02-11

- Q: What form should the build-time flag take? → A: Use a Cargo feature flag (e.g., `internal-llm`) checked in build and code; disable via `--no-default-features` or `--features`.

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

### User Story 1 - Build Without Internal LLM (Priority: P1)

As a developer building on macOS, I want a build-time flag to skip internal local LLM artifacts so the app can build without local LLM dependencies.

**Why this priority**: This removes a build blocker on macOS and enables shipping and testing without local LLM support.

**Independent Test**: Enable the flag and perform a full build; the build completes without requiring internal local LLM artifacts.

**Acceptance Scenarios**:

1. **Given** the build flag is enabled, **When** a full build is run on macOS, **Then** the build completes without local LLM artifacts being required.
2. **Given** the build flag is disabled, **When** a full build is run, **Then** internal local LLM artifacts are included as normal.

---

### User Story 2 - Internal Processing Only When Selected (Priority: P2)

As a user, I want internal local LLM processing to run only when I explicitly choose the Internal option, so other providers are used otherwise.

**Why this priority**: Prevents accidental internal processing and ensures the selected provider controls behavior.

**Independent Test**: Select a non-internal provider and verify that internal processing is never invoked.

**Acceptance Scenarios**:

1. **Given** a non-internal provider is selected, **When** post-processing runs, **Then** internal local LLM processing is not invoked.
2. **Given** the Internal provider is selected and enabled, **When** post-processing runs, **Then** internal local LLM processing is invoked.

---

### User Story 3 - Internal Option Disabled When Flagged (Priority: P3)

As a user, I want the Internal option to be unavailable when internal local LLM support is disabled, so I can only choose providers that work.

**Why this priority**: Avoids broken selections and support issues when internal processing is not available.

**Independent Test**: Enable the build flag and verify the Internal option is disabled and cannot be selected.

**Acceptance Scenarios**:

1. **Given** the build flag is enabled, **When** the post-processing provider list is displayed, **Then** the Internal option is unavailable.

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

- A user has Internal saved as their provider when internal support becomes disabled; the system switches to a default external provider and informs the user.
- A post-processing request is triggered while Internal is disabled; the request must not attempt internal processing and should use the selected external provider or fail clearly.

## Requirements _(mandatory)_

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: System MUST provide a Cargo feature flag that disables internal local LLM artifacts.
- **FR-002**: When the build-time flag is enabled, the Internal post-processing option MUST be unavailable for selection.
- **FR-003**: When a non-internal provider is selected, the system MUST NOT invoke internal local LLM processing.
- **FR-004**: When Internal is selected and enabled, the system MUST run internal local LLM processing.
- **FR-005**: When internal support is disabled, the system MUST keep external post-processing providers fully functional.
- **FR-006**: If a user previously selected Internal but internal support is now disabled, the system MUST switch to a default external provider and inform the user.

### Key Entities

- **Post-Processing Provider**: The chosen processing mode (Internal or external providers) for post-processing runs.
- **Build Flag State**: Whether internal local LLM support is enabled or disabled for the build.
- **User Post-Processing Setting**: The user's saved provider selection and related preferences.

### Assumptions

- A default external provider is available when Internal is disabled.
- The post-processing provider list is configurable and can show an unavailable state for Internal.

## Success Criteria _(mandatory)_

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: With the build flag enabled, a full macOS build completes without requiring internal local LLM artifacts.
- **SC-002**: When the build flag is enabled, 100% of post-processing runs use external providers (no internal processing invoked).
- **SC-003**: Users can complete a post-processing run with an external provider on the first attempt when Internal is disabled.
- **SC-004**: Switching from Internal to an external provider after disabling internal support succeeds without user data loss.
