# Quickstart: Local LLM Q&A Inbox Smoke Test (Threaded)

## Prerequisites

- Local llama.cpp model configured in Debug Settings (model path must exist).
- Development build running: `bun run tauri dev`.

## Smoke Test Steps

1. Start the app and ensure a local LLM model path is set in the Debug section.
2. Record a normal transcript using the existing shortcut workflow.
3. Open the new Inbox section in the sidebar.
4. Select the thread created for the new transcript and confirm the question text appears.
5. Click Record Answer and speak a short response.
6. Wait for transcription to complete; confirm a Q&A block was appended to the transcript.
7. Verify the status shows "draft ready" and a draft narrative is stored.

## Expected Results

- A thread is created automatically for each new transcript.
- Inbox displays status changes from Needs Answer to Draft Ready.
- Q&A entries are stored and appended to the transcript text.
- Draft narrative is stored on the thread after the sentinel is returned.

## Troubleshooting

- If the model path is invalid, the thread status should move to Error with a visible message.
- If the question prompt output is malformed, the thread should remain stable and log an error.
