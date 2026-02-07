# Research: Notes Sync to Mock Server

## Decision: Reuse history sync cadence and settings

- **Decision**: Notes sync uses the same `sync_enabled`, `sync_endpoint`, and `use_mocked_sync` settings and the same startup + 5-minute interval schedule as history sync.
- **Rationale**: History sync is already scheduled on startup with a 5-minute interval in the backend. Reusing it satisfies the spec clarifications and keeps configuration simple.
- **Alternatives considered**:
  - Separate notes-only scheduler and settings. Rejected to avoid duplicating configuration and timing logic.

## Decision: Persist note sync status in notes.db

- **Decision**: Add sync_status, sync_attempts, last_sync_at, and last_sync_error to the notes database and Note DTO.
- **Rationale**: History sync already persists these fields; notes need similar durable status for UI updates and retries.
- **Alternatives considered**:
  - Derive status in memory only. Rejected because status would be lost across restarts.

## Decision: Mock sync behavior mirrors history sync

- **Decision**: Mock note sync always succeeds after a short delay, matching the history mock behavior pattern.
- **Rationale**: Consistent mock behavior keeps local testing predictable and aligns with the history sync contract.
- **Alternatives considered**:
  - Randomized mock failures. Rejected because it complicates deterministic tests.
