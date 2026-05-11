# Quickstart: Quick Hotkey Q&A Entry

## Prerequisites

- Feature branch checked out: `016-quick-hotkey-qa`
- App builds cleanly
- At least one history item in `needs_attention` state for positive quick-tap tests

## Validation Steps

1. Start the app in dev mode.
2. Create/prepare one recording that has follow-up questions (`needs_attention`).
3. Perform a long hold on the transcribe hotkey (>250ms).
4. Verify normal push-to-talk behavior: recording starts on press, stops on release, and transcription is produced.
5. Perform a quick tap on the transcribe hotkey (<=250ms) while not recording.
6. Verify app is brought to front, first needs-attention recording is selected/expanded, and interview mode is entered as if Answer Questions was clicked.
7. Remove or resolve all needs-attention recordings.
8. Perform a quick tap again and verify strict no-op (no focus change, no selection changes, no interview-mode changes, no recording changes).
9. Start a recording (hold hotkey) and while recording is active perform quick tap behavior.
10. Verify quick tap is ignored and recording flow remains uninterrupted.
11. Repeat quick taps rapidly (5-10 times) with one valid needs-attention target.
12. Verify no duplicate/contradictory interview activation states occur.

## Regression Checklist

- Push-to-talk remains default behavior.
- Cancel shortcut behavior remains unchanged.
- Existing Answer Questions button flow remains unchanged when clicked manually.
- Both shortcut backends (`tauri`, `handy_keys`) follow the same tap/hold outcome rules.

## Phase 6 Validation Notes (2026-02-12)

### Automated checks completed

- `cargo check` passed in `src-tauri/`.
- `bun run build` passed at repository root (`tsc && vite build`).

### Manual interactive checks pending

- Steps 3-12 require runtime keyboard/hotkey interaction and visual confirmation in the app UI.
- These remain to be executed in an interactive test session:
  - Hold hotkey path verification
  - Quick-tap focus + first needs-attention selection + interview mode entry
  - No-target no-op behavior
  - Active-recording tap-ignore behavior
  - Rapid-tap dedupe behavior
