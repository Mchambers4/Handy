# Research: Local LLM Q&A Inbox Smoke Test (Threaded)

## Decision 1: Persist threads and QA entries in history.db

- Decision: Store Thread and QAEntry in the same SQLite database as transcripts (history.db) using rusqlite_migration.
- Rationale: Keeps thread state colocated with transcript data, simplifies joins, and aligns with the clarified storage requirement.
- Alternatives considered: New SQLite database; tauri-plugin-store key/value data.

## Decision 2: Trigger Q&A pipeline after transcript save

- Decision: Hook the Q&A thread creation and question prompt from the transcript save flow right after HistoryManager::save_transcription completes.
- Rationale: This is the earliest reliable point where a transcript is persisted and has a stable id, and it preserves the non-blocking recording flow.
- Alternatives considered: Trigger from the frontend after history refresh; trigger inside HistoryManager migration logic.

## Decision 3: Reuse LocalLlmRunner with strict prompt output parsing

- Decision: Add question/final prompt helpers that reuse LocalLlmRunner and parse outputs strictly as `Q: <question>` or `NO_MORE_QUESTIONS`.
- Rationale: Uses existing local inference wiring while keeping the smoke test deterministic and easy to debug.
- Alternatives considered: JSON prompt protocol; llama-server or external inference service.

## Decision 4: Use Tauri commands plus events for Inbox state

- Decision: Expose new Tauri commands for listing threads and starting answer capture, and emit a `qa-thread-updated` event for UI refresh.
- Rationale: Matches existing history/notes patterns and keeps UI state recoverable after restarts.
- Alternatives considered: Polling only; pushing all data through existing history events.
