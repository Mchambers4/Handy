# Data Model — BP Notes Diagnostic Logging Signals (Telemetry v1)

## 1) TelemetryEvent

Canonical structured diagnostic record emitted by instrumentation points and consumed by UI/query/export flows.

Fields:

- `ts` (integer epoch milliseconds, required)
- `seq` (integer ingestion sequence, required; monotonic per store instance)
- `level` (enum, required: `debug | info | warn | error`)
- `event` (string, required; stable event name)
- `stage` (enum, required: `ui | audio | asr | post_process | persistence | llm | tts | sync | system`)
- `outcome` (enum, required: `started | progress | success | error | cancelled | timeout`)
- `session_id` (string, nullable)
- `entity_ids` (object, optional)
  - `history_entry_id` (string, optional)
  - `qa_thread_id` (string, optional)
  - `note_id` (string, optional)
  - `download_id` (string, optional)
- `duration_ms` (integer, optional)
- `error` (TelemetryError, optional)
- `context` (map<string, scalar>, optional; allowlisted keys only)

Validation rules:

- Closed enum values only; unknown values are rejected.
- `context` keys must be in safe allowlist; unknown keys are dropped.
- String context values are truncated to configured max length.
- Restricted data categories (transcript/Q&A/prompt/identity/full path) must not be persisted.

Ordering rules:

- Deterministic order is `ts ASC`, tie-break `seq ASC`.

---

## 2) TelemetryError

Structured diagnostic error descriptor.

Fields:

- `kind` (string, required; taxonomy-defined stable identifier)
- `message_sanitized` (string, optional)
- `code` (string, optional)
- `retryable` (boolean, optional)

Validation rules:

- `kind` must come from approved error taxonomy.
- `message_sanitized` must be redacted of sensitive details and path fragments.

---

## 3) TelemetryStore

Bounded local store of `TelemetryEvent` records persisted across restarts.

Fields:

- `capacity` (integer, required; default 2000)
- `events` (TelemetryEvent[], logical ring buffer)
- `dropped_count` (integer, required)
- `last_seq` (integer, required)
- `retention_config` (object, optional)

Validation rules:

- `events.length <= capacity` at all times.
- On overflow, oldest events are evicted first.
- Store remains available offline.

State transitions:

- `append`: validate/sanitize -> assign `seq` -> append/evict if needed.
- `clear`: remove all events and reset counters where appropriate.
- `rehydrate`: load persisted bounded snapshot on startup.

---

## 4) TelemetryQuery

Request model for retrieving filtered telemetry.

Fields:

- `since_ts` (integer, optional)
- `level` (Level[], optional)
- `stage` (Stage[], optional)
- `session_id` (string, optional)
- `limit` (integer, optional)

Filtering semantics:

- OR within each selected enum set.
- AND across filter groups.
- Results sorted deterministically (`ts`, `seq`) before limit application.

---

## 5) TelemetrySessionGroup

UI grouping projection for correlated timeline presentation.

Fields:

- `session_id` (string, nullable)
- `events` (TelemetryEvent[] sorted by `ts`, `seq`)
- `collapsed` (boolean)
- `counts` (object; totals by level/stage/outcome)

Behavior rules:

- `session_id = null` events may appear in a system/no-session group.
- Grouping does not mutate source event ordering.

---

## 6) SessionExport

Serializable payload for selected session export.

Fields:

- `events` (TelemetryEvent[])

Format rules:

- Must be pretty-printed JSON array.
- Must preserve deterministic event order.
