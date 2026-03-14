# Data Model — Archives (No Deletion) + Archive List View

## 1) Transcript

Represents a locally stored recording/transcription entry persisted in `transcription_history`.

Fields (relevant to this feature):

- `id` (integer, primary key)
- `title` (string, required)
- `transcription_text` (string, required)
- `timestamp` (integer epoch seconds, required)
- `updated_at` (integer epoch seconds, required)
- `archived_at` (integer epoch seconds, nullable; `NULL` = active)
- Existing sync and QA metadata fields remain unchanged

Validation rules:

- `archived_at` is nullable; when set, it must be a valid epoch timestamp.
- `updated_at` must be present for all records after migration.
- Archive action sets `archived_at` and updates `updated_at`.
- Unarchive action clears `archived_at` and updates `updated_at`.

State transitions:

- `active (archived_at=NULL)` -> `archived (archived_at=now)`
- `archived` -> `active (archived_at=NULL)`
- Repeated archive/unarchive on same target state are no-op idempotent transitions.

---

## 2) ArchiveListQuery

Input model for paginated archived transcript retrieval.

Fields:

- `limit` (integer, fixed to 50 for MVP)
- `offset` (integer, >= 0)
- `query` (string, optional)
- `date_from` (integer epoch seconds, optional)
- `date_to` (integer epoch seconds, optional)

Validation rules:

- `limit` must be 50 (or omitted and defaulted to 50).
- `offset` must be non-negative.
- If both dates are provided: `date_from <= date_to`.
- `query` filtering is case-sensitive over transcript text fields.

---

## 3) ArchiveListItem

Row-level archive projection used by Archive list UI.

Fields:

- `id` (integer, required)
- `primary_text` (string; title or first-line snippet, timestamp fallback)
- `secondary_text` (string; date/time plus available context)
- `title` (string, required)
- `transcription_text` (string, required)
- `timestamp` (integer epoch seconds, required)
- `updated_at` (integer epoch seconds, required)
- `archived_at` (integer epoch seconds, required for archive list)

Validation rules:

- Archive list includes only rows where `archived_at` is not null.
- Default ordering: `archived_at DESC, updated_at DESC`.

---

## 4) ArchiveListPage

Paginated response envelope for archive view.

Fields:

- `items` (`ArchiveListItem[]`)
- `offset` (integer)
- `limit` (integer, 50)
- `has_previous` (boolean)
- `has_next` (boolean)
- `total` (integer, optional if expensive; recommended for pager UX)

Validation rules:

- `items.length <= limit`.
- `has_previous = offset > 0`.
- `has_next` true when additional rows exist beyond current page.

---

## 5) ArchiveMutationResult

Result semantics for archive and unarchive commands.

Fields:

- `id` (integer)
- `state` (enum: `archived | active`)
- `changed` (boolean; false when idempotent no-op)

Validation rules:

- Missing ID returns error response and does not mutate state.
- Successful mutation emits list-refresh event so History and Archive surfaces reconcile.
