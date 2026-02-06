# Research: Transcript History Sync Status

## Decision 1: Store sync state in the existing history table

- Decision: Add sync columns to `transcription_history` and treat SQLite as the single source of truth for sync status.
- Rationale: History already uses SQLite with `rusqlite_migration`; adding columns preserves the current architecture and avoids a parallel store.
- Alternatives considered: Separate sync table; in-memory cache only.

## Decision 2: Rust-side sync engine with sequential processing

- Decision: Implement sync attempts in Rust and process entries one at a time, emitting UI events on status changes.
- Rationale: Backend already owns DB access and can update rows atomically; sequential processing matches clarified requirements and avoids concurrency issues.
- Alternatives considered: Frontend-driven sync; parallel sync queue.

## Decision 3: Use explicit sync update events

- Decision: Emit a dedicated event (e.g., `history-sync-updated`) with entry id and status, and reuse `history-updated` when bulk refresh is needed.
- Rationale: UI needs immediate updates without full reload; events align with existing Tauri event patterns in History.
- Alternatives considered: Polling the history list; reloading the full list on every change.

## Decision 4: Mock vs real endpoint toggle via settings

- Decision: Add settings flags for `sync_enabled`, `sync_mocked`, and `sync_endpoint_url` read by the sync engine.
- Rationale: Keeps UI ignorant of transport mode and enables dev/test without changing UI code.
- Alternatives considered: Separate build flags; frontend selection logic.

## Decision 5: HTTP contract for real sync endpoint

- Decision: POST transcript payloads to a single endpoint returning a receipt with `synced_at` on success.
- Rationale: Simple, standard REST pattern that maps directly to sync attempts and allows straightforward success/failure handling.
- Alternatives considered: Multi-step idempotent protocol; batching payloads.
