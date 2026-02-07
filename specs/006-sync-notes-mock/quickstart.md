# Quickstart: Notes Sync to Mock Server

## Prerequisites

- Notes feature enabled in the app.
- History sync setting enabled (shared toggle for notes sync).
- Mock sync enabled (use_mocked_sync = true).

## Verify Notes Sync

1. Launch the app and open the Notes view.
2. Create a new note and enter some text.
3. Wait for the next sync cycle (startup + periodic every 5 minutes).
4. Confirm the note shows a synced status indicator in the notes list.

## Verify Retry Flow

1. Force a mock failure (e.g., temporarily switch to real sync with an invalid endpoint).
2. Wait for a sync cycle and confirm the note shows failed status.
3. Trigger manual retry from the notes list (retry icon appears on failed notes).
4. Confirm status updates to synced after a successful retry.

## Expected Results

- Status indicators update within 2 seconds of sync completion.
- Notes sync status persists across app restarts.
