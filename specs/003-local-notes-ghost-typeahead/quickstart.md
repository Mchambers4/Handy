# Quickstart: Local Notes with Ghost Typeahead

## Prerequisites

- Rust (latest stable)
- Bun

## Run the app (dev)

```bash
bun install
bun run tauri dev
```

## Manual smoke test

1. Open the notes view.
2. Create a new note and type several lines; confirm word wrap.
3. Pause typing for 400 ms; confirm a brief saving indicator appears.
4. Close and reopen the app; confirm the note persists.
5. Type a word prefix and wait for a ghost suggestion; press Tab to accept.
6. Undo once; confirm the accepted suggestion is reverted in a single step.
7. Press Esc or move the cursor; confirm the suggestion clears.

## E2E smoke test plan (future)

1. Launch the app, open the Notes view, and create a new note.
2. Type multiple lines, wait for autosave, then force-quit the app.
3. Relaunch the app and confirm the note content persisted and is editable.
4. Create a second note, confirm list ordering updates after edits.
5. Soft delete a note and confirm it disappears from the list.
6. Trigger a ghost suggestion, accept with Tab, and undo once.
7. Trigger another suggestion, dismiss with Esc, and confirm no text is inserted.
