# Quickstart: AI Prompt Settings

## Prerequisites

- Development build running: `bun run tauri dev`.
- Local LLM model path configured in Debug Settings (used by QA pipeline).

## Smoke Test Steps

1. Open Settings and navigate to Debug.
2. Edit the Q and A prompt and save.
3. Edit the report prompt and save.
4. Start a new QA thread (record a transcript, then open the Inbox).
5. Verify the next question reflects the edited Q and A prompt behavior.
6. Complete the QA flow and verify the generated report reflects the edited report prompt.
7. Restart the app and confirm the saved prompts are restored in the Debug UI.

## Expected Results

- Prompt edits persist locally and reload on startup.
- QA question selection uses the saved Q and A prompt.
- Report generation uses the saved report prompt.

## Troubleshooting

- If saving fails, confirm the prompt is non-empty and <= 8,000 characters.
- If the QA flow does not change, verify the prompts were saved and the thread was re-run after the update.
