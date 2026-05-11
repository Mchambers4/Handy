# Quickstart: Recordings Queue Review Surface

## Prerequisites

- Bun installed
- Tauri prerequisites installed

## Run Locally

```bash
bun install
bun run dev
```

## Manual Verification Checklist

1. Open the Recordings page with at least one recording that has unanswered clarifications.
2. Confirm the hero states attention is required and shows the oldest unanswered question with a single primary action.
3. Verify the list groups recordings into "Needs attention" and "Ready for review" (and "Earlier/archived" when applicable).
4. Open a recording and confirm the three sections appear in order: Transcript, Follow-up Q&A, Draft Narrative.
5. Confirm unanswered questions render as "Not yet answered." in the Q&A section.
6. If draft narrative is missing, confirm copy actions are hidden and "No narrative yet" is shown.
7. If draft narrative exists, use copy actions and confirm a light success message appears.
8. Verify new/updated text is English only.
