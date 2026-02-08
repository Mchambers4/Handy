# Data Model: Transcript History Sync Status

## Entities

### HistoryEntry

Represents a transcript record stored in the local history database.

Fields:

- id: integer, primary key
- file_name: string
- timestamp: integer (unix seconds)
- saved: boolean
- title: string
- transcription_text: string
- post_processed_text: string, nullable
- post_process_prompt: string, nullable
- sync_status: string (enum: synced, failed, pending)
- sync_attempts: integer, default 0
- last_sync_at: integer, nullable (unix seconds)
- last_sync_error: string, nullable

Validation rules:

- sync_status must be one of: synced, failed, pending
- sync_attempts must be >= 0

State transitions:

- pending -> synced (on successful sync)
- pending -> failed (on failed sync)
- failed -> synced (on successful retry)
- failed -> failed (on retry failure, attempts incremented)

### SyncAttempt (conceptual)

Represents a sync try for an entry. Not persisted as a separate table in this phase.

Fields:

- entry_id: integer
- attempted_at: integer
- outcome: string (success, failure)
- error_message: string, nullable

## Relationships

- HistoryEntry can have zero or more SyncAttempt events over time (tracked via fields, not separate rows).
