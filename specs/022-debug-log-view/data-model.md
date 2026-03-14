# Data Model — In-App Debug Log View

## 1) DiagnosticEvent

Represents one log row displayed in the in-app Logs view.

Fields:

- `id` (string, required; monotonic or unique per session)
- `timestamp` (integer epoch milliseconds, required)
- `severity` (enum, required: `debug | info | warn | error`)
- `tag` (string, required; value from approved flat taxonomy)
- `message` (string, required)
- `source` (string, optional; subsystem/component identifier)
- `context` (object/map, optional; structured metadata for diagnostics)

Validation rules:

- `severity` must be normalized to the fixed enum before display.
- `tag` must be taxonomy-compliant; unknown values map to a fallback tag.
- `message` must be non-empty and safe to render in plain text feed.

State notes:

- Event is immutable once appended to session buffer.

---

## 2) TagTaxonomy

Approved flat list of tags used for filtering and consistency.

Fields:

- `tags` (string[], required; unique values)
- `version` (string, optional; taxonomy revision marker)

Validation rules:

- No duplicate tags.
- Tag set must collectively cover feature, operational, and architectural concerns.
- Tags remain flat (no parent category hierarchy in data contract/UI filter).

---

## 3) LogFilterState

User-selected filters that determine visible rows.

Fields:

- `selected_severities` (Severity[], optional; empty means all severities)
- `selected_tags` (string[], optional; empty means all tags)

Validation rules:

- Selected severities must be subset of allowed enum.
- Selected tags must be subset of taxonomy plus fallback tag where applicable.

Matching semantics:

- OR within `selected_severities`.
- OR within `selected_tags`.
- AND between severity result set and tag result set.

---

## 4) LogSessionBuffer

Bounded in-memory collection for active app runtime.

Fields:

- `events` (DiagnosticEvent[], ordered oldest -> newest)
- `capacity` (integer, required; default planning target 5,000)
- `dropped_count` (integer, required; number of evicted rows in current session)

Validation rules:

- `events.length <= capacity` at all times.
- On append when full: evict oldest event(s), then append new event.
- Buffer is cleared on app restart.

State transitions:

- `append`: add event, evict oldest if needed.
- `clear-on-restart`: reset events and dropped count for new session.

---

## 5) LogsFeedSnapshot

Payload returned to initialize/render the Logs view.

Fields:

- `events` (DiagnosticEvent[])
- `available_severities` (Severity[]; fixed enum)
- `available_tags` (string[]; taxonomy values)
- `buffer_capacity` (integer)
- `dropped_count` (integer)

Validation rules:

- `available_severities` always contains exactly `debug, info, warn, error`.
- `available_tags` reflects current taxonomy list.
- Snapshot ordering is chronological by event timestamp (oldest -> newest for feed accumulation).
