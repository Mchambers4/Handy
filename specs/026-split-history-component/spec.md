# Feature Specification: History screen refactor: split large component safely (pass 1)

**Feature Branch**: `026-split-history-component`  
**Created**: 2026-03-01  
**Status**: Draft  
**Input**: User description: "Refactor the History screen and its large child component to reduce duplication and isolate concerns while preserving runtime behavior exactly."

## Clarifications

### Session 2026-03-01

- Q: Should file-size reduction remain a hard measurable target? → A: Keep a hard target of at least 30% reduction in the main History file.
- Q: How strict should entry-detail API compatibility be? → A: Exact compatibility for exported component and imperative ref type names/signatures.
- Q: What parity evidence is required for this pass? → A: User-visible behavior parity only; no internal sequence trace matching requirement.
- Q: What minimum extraction target is required in pass 1? → A: Extract both hero section rendering and queue-group rendering.

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Maintain behavior while refactoring (Priority: P1)

As a user of the History screen, I can complete all existing recording-review workflows after the refactor with no visible behavior changes.

**Why this priority**: The feature is explicitly a safety-first refactor, so preserving current behavior is the primary value.

**Independent Test**: Can be fully tested by running the existing History smoke flow end-to-end and confirming no observable changes in outcomes, timing, or interaction behavior.

**Acceptance Scenarios**:

1. **Given** an incident list with selectable entries, **When** the user selects, expands, and collapses entries, **Then** the same entry activation, expansion state, and queue grouping behavior occur as before.
2. **Given** interview-mode and follow-up questions are available, **When** the user arms answer capture, cancels arming, or submits typed answers, **Then** arming state transitions and question progression match existing behavior.
3. **Given** report versions exist, **When** the user reviews, edits, saves, finalizes, and sends pass-on, **Then** all versioning and pass-on outcomes match existing behavior.

---

### User Story 2 - Improve maintainability of History UI (Priority: P2)

As a developer, I can work on smaller, clearly bounded History UI modules so changes are easier to review and reason about.

**Why this priority**: Lower cognitive load and smaller file boundaries reduce regression risk in future changes.

**Independent Test**: Can be tested by reviewing file/module boundaries and confirming the main History file is substantially reduced while keeping external component contracts stable.

**Acceptance Scenarios**:

1. **Given** the refactored codebase, **When** a developer opens the History screen implementation, **Then** repeated queue-group rendering logic is centralized and reused rather than duplicated.
2. **Given** the refactored codebase, **When** a developer uses the entry-detail view contract as before, **Then** input compatibility and imperative-action compatibility are preserved.

---

### User Story 3 - Preserve accessibility and interaction fidelity (Priority: P3)

As a keyboard and assistive-technology user, I can navigate and operate the History screen controls exactly as before.

**Why this priority**: Mechanical refactors must not degrade accessibility semantics or keyboard behavior.

**Independent Test**: Can be tested by keyboard-only navigation of the more-menu and entry toggles, verifying role/aria semantics and focus restoration behavior.

**Acceptance Scenarios**:

1. **Given** the active-incident more-menu is opened, **When** the user navigates via keyboard and dismisses it, **Then** arrow/home/end/escape behavior and focus restoration remain unchanged.
2. **Given** a collapsed entry card, **When** the user activates it via keyboard, **Then** activation and expansion behavior remain unchanged.

---

### Edge Cases

- Queue sections with zero items still render/omit exactly as today, including label visibility rules and ordering.
- Listener and polling cleanup still occurs when components unmount or dependencies change, preventing duplicate subscriptions or leaked timers.
- Active incident references that become invalid (deleted/archived/missing) still disarm and recover exactly as before.
- QA thread detail preloading and refresh events still handle missing or failed thread fetches without breaking the screen.
- More-menu state and delete-arm confirmation state still reset correctly on active entry changes.
- Read-only/editable report-version states still enforce the same action enable/disable behavior.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: The History screen MUST be refactored into smaller, clearly bounded UI modules while preserving existing runtime behavior.
- **FR-002**: Repeated queue-group rendering patterns MUST be consolidated so queue section rendering is defined once and reused.
- **FR-003**: The external contract of the entry-detail component MUST remain exactly compatible in this pass, including exported component/ref type names and call signatures.
- **FR-004**: Existing interaction behavior MUST remain unchanged for incident selection, expansion/collapse, copy actions, archive confirmation, interview mode, typed answers, question arming/cancel, question regeneration, draft regeneration/update, draft save, finalize, start-new-draft, and pass-on send.
- **FR-005**: Existing listener and polling behavior MUST remain unchanged, including event coverage, polling cadence, side-effect ordering, and cleanup behavior.
- **FR-006**: Existing backend integration contracts MUST remain unchanged, including identifiers, payload structure, and observable timing expectations.
- **FR-007**: Queue grouping categorization, ordering, and section labeling MUST remain unchanged.
- **FR-008**: Accessibility semantics and keyboard/focus behavior MUST remain unchanged, including roles, aria attributes, menu keyboard navigation, and focus restoration.
- **FR-009**: The refactor MUST not introduce new dependencies and MUST maintain current type-safety and lint cleanliness.
- **FR-010**: Pass 1 MUST extract at minimum the hero section rendering and queue-group rendering into separate modules while keeping controller logic behavior unchanged.

### Assumptions

- This pass is limited to presentational/module extraction and prop plumbing; controller logic restructuring is deferred.
- Existing automated and manual test coverage is sufficient to detect unintended behavior drift for this scope.
- "Substantially reduced" main History file size is judged by reviewable, meaningful reduction rather than a fixed line-count target.

### Key Entities _(include if feature involves data)_

- **History Screen Composition**: The top-level arrangement of hero, queue sections, and expanded/collapsed entry views.
- **History Entry View Contract**: The public component contract for a single entry view, including incoming display/control inputs and imperative actions.
- **Queue Group Section**: A reusable rendering unit for a labeled list of entries in a specific processing state.
- **Interaction Contract Set**: Existing user-visible behaviors and integration expectations (arming, report workflow, event handling, polling, accessibility).

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: 100% of defined manual smoke scenarios for the History screen pass without user-visible behavior regressions.
- **SC-002**: Build and static checks complete with zero new type or lint violations introduced by the refactor.
- **SC-003**: The main History screen file is reduced by at least 30% in lines (hard acceptance threshold) while preserving external behavior and contracts.
- **SC-004**: At least 2 repeated queue/section rendering patterns are replaced by shared reusable rendering structures.
