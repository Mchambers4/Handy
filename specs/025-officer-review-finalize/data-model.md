# Data Model — Officer Review & Finalize Workflow

## 1) HistoryEntry (existing)

Represents one recording review context and owns transcript, follow-up Q&A, and report versions.

Relevant fields (existing + feature interaction):

- `id` (string, required)
- `transcript_content` (string, existing)
- `follow_up_qa_content` (string/object, existing)

Rules:

- Report version chains are partitioned by `history_entry_id`.
- Current selected version is derived as max `version_number` for this entry.

---

## 2) ReportVersion (new persisted entity)

Immutable report snapshot stored in SQLite `report_versions`.

Fields:

- `id` (string, PK)
- `history_entry_id` (string, required; FK to history entry)
- `version_number` (integer, required; unique per history entry)
- `status` (enum, required: `draft | final`)
- `source_type` (enum, required: `llm | manual | hybrid`)
- `created_at` (integer, required; unix ms)
- `content` (string, required)
- `manual_modified` (integer, required; `0 | 1`, default `0`)
- `metadata_json` (string, optional; prompt/model/provenance details)

Indexes/constraints:

- `idx_report_versions_history_entry_id` on `history_entry_id`
- unique(`history_entry_id`, `version_number`)

Validation rules:

- `content` must be non-empty for persisted versions.
- `status=final` versions are read-only and never edited in place.
- `version_number` increments by exactly +1 from current max per `history_entry_id` at create-time.

State transitions:

- `draft` → new `draft` (manual save, update draft, make editable copy)
- `draft` → new `final` (finalize action)
- `final` → new `draft` (make editable copy only; original final remains immutable)

---

## 3) ReportVersionSummary (read model)

Lightweight list payload for version selector UI.

Fields:

- `id` (string)
- `history_entry_id` (string)
- `version_number` (integer)
- `status` (`draft | final`)
- `source_type` (`llm | manual | hybrid`)
- `created_at` (unix ms)
- `manual_modified` (`0 | 1`)

Rules:

- Returned newest-first by `version_number DESC`.
- Used for labels such as `Version N (Draft/Final)` and timestamp display.

---

## 4) PassOnSubmissionState (workflow state)

Represents current pass-on status for a history entry and finalized version selection.

Fields:

- `history_entry_id` (string, required)
- `final_version_id` (string, required)
- `status` (enum: `queued | failed | cancelled | sent`)
- `updated_at` (integer, required)

Rules:

- Submission command in this phase is local/stubbed; at minimum emits `queued`.
- UI blocks duplicate sends while latest status is `queued`.
- UI allows resubmission only when latest status is terminal non-queued (`failed`/`cancelled`/future terminals).

---

## 5) Events

### `report-versions-updated`

Payload:

- `history_entry_id` (string, required)

Emission points:

- After creating new draft/final version
- After finalize action creates new final version
- After make-editable-copy creates new draft version

### `pass-on-status-updated`

Payload:

- `history_entry_id` (string, required)
- `status` (string, required)
- `final_version_id` (string, optional)

Emission points:

- After submit pass-on queues request
- After any future status transition updates
