# Data Model: Notes Sync to Mock Server

## Entities

### Note

- **id**: string (UUID)
- **title**: string | null
- **body**: string
- **created_at**: string (RFC3339)
- **updated_at**: string (RFC3339)
- **deleted_at**: string | null (RFC3339)
- **sync_status**: string (pending | synced | failed)
- **sync_attempts**: number
- **last_sync_at**: string | null (RFC3339)
- **last_sync_error**: string | null

### Sync Attempt (derived)

- **note_id**: string
- **attempted_at**: string (RFC3339)
- **status**: string (synced | failed)
- **error**: string | null

## Relationships

- A Note has many Sync Attempts (derived from the latest sync metadata).

## Validation Rules

- sync_status defaults to pending for new notes.
- sync_attempts resets to 0 on successful sync.
- last_sync_at updated on every sync attempt (success or failure).
- last_sync_error only set on failed sync attempts.

## State Transitions

- pending -> synced on successful sync.
- pending -> failed on failed sync.
- failed -> synced on successful retry.
- failed -> failed on subsequent failed retry (sync_attempts increments).
