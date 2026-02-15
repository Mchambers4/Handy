# Feature Specification: BP Notes Diagnostic Logging Signals (Telemetry v1)

**Feature Branch**: `023-telemetry-v1-signals`  
**Created**: 2026-02-15  
**Status**: Draft  
**Input**: User description: "Implement structured diagnostic logging / telemetry v1 with canonical event envelope, bounded retention, correlation, privacy-safe event signals across UI/audio/ASR/persistence/LLM/TTS/sync, and enhanced in-app log viewer filtering/grouping/export."

## Clarifications

### Session 2026-02-15

- Q: Should Telemetry v1 enum values remain open or be specified as closed sets in the spec? → A: Closed sets must be specified in the spec now.
- Q: What retention scope should Telemetry v1 use? → A: Persist bounded logs locally across restarts with the same retention cap.
- Q: How should telemetry `context` be constrained for privacy? → A: Use a predefined safe-key allowlist, drop unknown keys, and truncate long values.
- Q: What ordering guarantee should telemetry reads use? → A: Deterministic ordering by ascending timestamp, tie-broken by ingestion sequence.
- Q: What format should session export use? → A: Export selected session as one pretty-printed JSON array file.

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Correlated session diagnostics in app (Priority: P1)

As a developer or QA operator, I can view structured diagnostic events in the existing in-app logs interface, grouped by session and filterable by stage/outcome/level, so I can debug end-to-end session behavior without leaving the app.

**Why this priority**: This is the core user value and immediate debugging path for Telemetry v1.

**Independent Test**: Start one hotkey recording session and verify the logs view shows a correlated session timeline with expected stage transitions and filter/group controls.

**Acceptance Scenarios**:

1. **Given** debug logs are enabled and a recording session starts, **When** the user opens the logs interface, **Then** events for that session are visible and grouped under a shared `session_id`.
2. **Given** the logs interface has mixed event levels/stages/outcomes, **When** the user applies filters, **Then** only matching events remain visible.
3. **Given** grouped session results are shown, **When** the user collapses or expands a session group, **Then** events are hidden or displayed without losing filter state.
4. **Given** a selected session group, **When** the user exports that session, **Then** a pretty-printed JSON array file of that session’s ordered events is produced.

---

### User Story 2 - Privacy-safe structured telemetry capture (Priority: P2)

As an internal maintainer, I can rely on a canonical telemetry envelope and standardized error taxonomy, so runtime diagnostics are consistent across backend and UI while avoiding sensitive content.

**Why this priority**: Consistency and privacy guarantees prevent unsafe logs and improve triage speed.

**Independent Test**: Emit representative events from each required stage and verify envelope fields, error taxonomy values, and redaction rules are applied.

**Acceptance Scenarios**:

1. **Given** telemetry events are emitted from different subsystems, **When** they are inspected, **Then** each event conforms to the canonical envelope fields and enum values.
2. **Given** raw error messages may contain unsafe details, **When** telemetry stores error payloads, **Then** path and payload-sensitive data are sanitized before display/storage.
3. **Given** transcript, Q&A, prompt, and identity inputs exist in runtime memory, **When** telemetry events are generated, **Then** those content fields do not appear in event payloads.

---

### User Story 3 - Reliable bounded retention and query API (Priority: P3)

As a developer, I can query recent events through a single telemetry read API with bounded retention behavior, so diagnostics remain performant and available offline.

**Why this priority**: Bounded storage and retrieval are required for production safety and sustainable diagnostics.

**Independent Test**: Emit more than configured capacity events, query with filters/limits, and verify eviction behavior plus API filtering correctness.

**Acceptance Scenarios**:

1. **Given** telemetry capacity is exceeded, **When** additional events are emitted, **Then** oldest events are evicted and newer events remain available.
2. **Given** the read API is called with `since_ts`, `level`, `stage`, `session_id`, and `limit`, **When** results are returned, **Then** only matching events are included in stable order.
3. **Given** no network connectivity, **When** telemetry is used, **Then** event capture and viewing continue to operate locally.

### Edge Cases

- App starts before any session exists: system-level events may have `session_id = null` until session establishment.
- Session is canceled or times out: session flow still emits terminal `session_finished` with `outcome` reflecting cancellation/timeout.
- Multiple overlapping async operations in one session: events remain queryable by shared `session_id` with stage-specific `entity_ids` where available.
- Telemetry store reaches capacity during spikes: ring buffer eviction preserves most recent events without app crash or blocking core workflows.
- Unsafe error message includes file paths or large payload snippets: message is sanitized before persistence/render.
- UI filter selection yields zero records: interface shows explicit no-results state and allows quick reset.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: The system MUST define one canonical `TelemetryEvent` envelope shared by backend and UI with fields: `ts`, `level`, `event`, `stage`, `outcome`, `session_id`, `entity_ids`, optional `duration_ms`, optional `error`, and optional safe `context`.
- **FR-002**: The system MUST provide closed, stable enum sets for `level`, `stage`, and `outcome` exactly as specified for Telemetry v1.
- **FR-003**: The system MUST provide one documented telemetry emission interface used by all instrumentation points.
- **FR-004**: The system MUST provide one telemetry query interface supporting filters for time, level, stage, session identifier, and result limit.
- **FR-005**: The system MUST maintain a bounded in-memory ring buffer with default capacity 2000 events and deterministic eviction of oldest records.
- **FR-006**: The system MUST persist telemetry locally across app restarts while enforcing the same bounded retention cap and deterministic oldest-first eviction.
- **FR-007**: The system MUST operate fully offline for capture, storage, query, and viewer functionality.
- **FR-008**: The system MUST support correlation identifiers including `session_id` and optional `history_entry_id`, `qa_thread_id`, `note_id`, and `download_id`.
- **FR-009**: The system MUST emit Telemetry v1 events for required lifecycle points across UI, audio, ASR, persistence, LLM/Q&A, TTS, downloads/models, sync, and system stages.
- **FR-010**: The system MUST include an error taxonomy with stable `error.kind` values and optional sanitized metadata (`message_sanitized`, `code`, `retryable`).
- **FR-011**: The system MUST NOT log transcript text, Q&A content, prompts, full file paths, or officer identity fields.
- **FR-012**: The system MUST sanitize error messages before storage/display to remove paths and oversized unsafe payload fragments.
- **FR-019**: The system MUST enforce a predefined allowlist of safe telemetry `context` keys, MUST drop unknown keys, and MUST truncate long context values before persistence or display.
- **FR-013**: The existing UI logs interface MUST continue functioning and be enhanced with filters for `level`, `stage`, and `outcome`.
- **FR-014**: The UI logs interface MUST support grouping by `session_id` with collapsible session groups.
- **FR-015**: The UI logs interface MUST provide quick actions for copy event JSON, export selected session as a pretty-printed JSON array file, and clear logs.
- **FR-016**: Event detail view MUST present canonical envelope fields in a readable structured format.
- **FR-017**: The system MUST provide backend/serialization tests covering schema stability, ring buffer bounds/eviction, and query filtering behavior.
- **FR-018**: The system MUST provide at least one smoke-path verification that critical session events are emitted in expected order.
- **FR-020**: Telemetry query results, session-group rendering, and exports MUST use deterministic ordering by ascending `ts`, with ties resolved by ingestion sequence.

### Telemetry v1 Closed Enums

- **Level**: `debug`, `info`, `warn`, `error`
- **Stage**: `ui`, `audio`, `asr`, `post_process`, `persistence`, `llm`, `tts`, `sync`, `system`
- **Outcome**: `started`, `progress`, `success`, `error`, `cancelled`, `timeout`

### Key Entities _(include if feature involves data)_

- **TelemetryEvent**: Canonical diagnostic event envelope containing timestamp, severity, stage, outcome, correlation IDs, optional duration, optional sanitized error object, allowlisted/truncated safe scalar context, and an internal ingestion sequence for deterministic ordering.
- **TelemetryEntityIds**: Optional event-linked identifiers (`history_entry_id`, `qa_thread_id`, `note_id`, `download_id`) used for cross-subsystem correlation.
- **TelemetryError**: Structured diagnostic error payload with stable `kind` and optional sanitized details.
- **TelemetryStore**: Bounded local diagnostics store implementing ring-buffer retention with durable local persistence across app restarts.
- **TelemetryQuery**: Filter request model for telemetry retrieval (`since_ts`, `level`, `stage`, `session_id`, `limit`).
- **TelemetrySessionGroup**: UI grouping model representing one correlated session and its ordered events.

### Assumptions

- Existing managers/commands already expose enough lifecycle points to instrument Telemetry v1 without major architectural rewrites.
- Existing in-app logs UI can be incrementally upgraded rather than replaced.
- Local persistence can use a minimal implementation as long as bounded retention and restart continuity are guaranteed.
- Telemetry v1 prioritizes diagnostic utility and consistency over analytics aggregation features.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: For a standard hotkey recording session, 100% of internal validation runs produce a correlated event chain containing session start, intermediate stages, and session finish in ordered timeline view.
- **SC-002**: At least 95% of sampled telemetry events generated during validation conform to the canonical envelope and enum taxonomy without schema violations.
- **SC-003**: In privacy validation checks, 0 sampled events contain restricted content categories (transcript/Q&A/prompt text, full file paths, officer identity fields).
- **SC-004**: Under sustained emission beyond capacity, store size remains bounded and newest-event availability stays at 100% for the configured ring buffer window.
- **SC-005**: In UI usability checks, at least 90% of testers can isolate a target failure using `level+stage+outcome` filters and session grouping in under 60 seconds.
