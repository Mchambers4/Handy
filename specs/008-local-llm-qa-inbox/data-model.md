# Data Model: Local LLM Q&A Inbox Smoke Test (Threaded)

## Overview

Thread and QAEntry are persisted in the same SQLite database as transcripts (history.db). Transcripts are stored in the existing `transcription_history` table and are augmented by appending a rendered Q&A section to `transcription_text`.

## Entities

### Thread

Represents the Q&A lifecycle for one transcript.

Proposed table: `qa_threads`

- `id` (TEXT, primary key, UUID)
- `transcript_id` (INTEGER, not null, FK -> transcription_history.id)
- `status` (TEXT, not null) enum: `captured`, `needs_answer`, `ready_for_final`, `draft_ready`, `error`
- `step_index` (INTEGER, not null, default 0)
- `current_question` (TEXT, nullable)
- `draft_narrative` (TEXT, nullable)
- `last_error` (TEXT, nullable)
- `created_at` (INTEGER, not null, unix timestamp)
- `updated_at` (INTEGER, not null, unix timestamp)

Indexes/constraints:

- Unique index on `transcript_id` to avoid duplicate threads.

State transitions:

- `captured` -> `needs_answer` (first question queued)
- `needs_answer` -> `ready_for_final` (question prompt returns sentinel)
- `needs_answer` -> `error` (prompt failure or invalid model path)
- `ready_for_final` -> `draft_ready` (final prompt succeeded)
- Any state -> `error` (prompt execution failure)

### QAEntry

Represents a question/answer pair for a thread step.

Proposed table: `qa_entries`

- `id` (INTEGER, primary key, autoincrement)
- `thread_id` (TEXT, not null, FK -> qa_threads.id)
- `step_index` (INTEGER, not null)
- `question` (TEXT, not null)
- `answer` (TEXT, not null)
- `created_at` (INTEGER, not null, unix timestamp)

Indexes/constraints:

- Unique index on (`thread_id`, `step_index`) to enforce idempotency.

### Transcript (existing)

Stored in `transcription_history` (history.db).

- ## `transcription_text` is updated to append a rendered Q&A block:
  Q: <question>
  A: <answer>
  ***

Validation rules:

- `question` and `answer` must be non-empty strings after trimming.
- `status` must be one of the allowed enum values.

## Relationships

- `qa_threads.transcript_id` -> `transcription_history.id` (one-to-one)
- `qa_entries.thread_id` -> `qa_threads.id` (one-to-many)
