# Research: Local Notes with Ghost Typeahead

## Decision 1: Use a dedicated notes database file

- **Decision**: Store notes in a new SQLite database file (notes.db) under the app data directory, using rusqlite and rusqlite_migration for schema management.
- **Rationale**: Separates notes from transcription history data, keeps migrations isolated, and follows the established manager pattern for database setup and app_data_dir storage.
- **Alternatives considered**: Add the notes table to history.db to reuse an existing database file; use tauri-plugin-sql on the frontend for all CRUD operations.

## Decision 2: CodeMirror 6 for the editor core

- **Decision**: Use CodeMirror 6 in plain-text mode with word wrap and inline decorations for ghost text.
- **Rationale**: CodeMirror 6 provides stable cursor/selection behavior, precise inline decorations, and composability for custom suggestion behavior.
- **Alternatives considered**: Native contenteditable with custom overlay rendering; Monaco Editor configured for plain text.

## Decision 3: Deterministic suggestion provider with inline decorations

- **Decision**: Implement a frontend suggestion provider that uses a small fixed dictionary keyed by the last word prefix, with debounce and stale-response protection, and render suggestions as inline decorations.
- **Rationale**: Deterministic behavior is fast, testable, and aligns with the mock-only scope while preserving the final UX shape.
- **Alternatives considered**: Rotating canned phrases unrelated to cursor context; using recent words from the note body as dynamic suggestions.

## Decision 4: Testing approach for core behaviors

- **Decision**: Use cargo test for Rust manager/command logic and add Vitest + React Testing Library for frontend unit tests around suggestion acceptance, dismissal, and autosave debounce.
- **Rationale**: Matches the existing Rust test flow and provides a standard frontend test harness for UI behaviors without introducing end-to-end infrastructure.
- **Alternatives considered**: Cypress or Playwright for full end-to-end tests; only manual testing for frontend behavior.
