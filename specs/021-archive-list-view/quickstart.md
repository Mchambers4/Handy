# Quickstart — Archives (No Deletion) + Archive List View

## Prerequisites

- Install dependencies: `bun install`
- Work from branch: `021-archive-list-view`
- Ensure local model setup exists if running full app flows (`src-tauri/resources/models/silero_vad_v4.onnx`)

## 1) Run app and verify navigation

1. Start app: `bun run tauri dev`
2. Confirm sidebar includes top-level `Archive` item.
3. Navigate between `History` and `Archive`.

Expected result:

- Archive is accessible from top-level navigation.
- No workflow interruption in normal capture/history usage.

## 2) Validate archive replaces delete

1. Open History and locate an existing transcript.
2. Trigger row action previously used for delete (now `Archive`).
3. Observe History list refresh.

Expected result:

- Item disappears from default History immediately.
- No delete action is available in UI.
- Local app remains stable.

## 3) Validate archive list page behavior

1. Open Archive section.
2. Confirm rows show primary and secondary text lines.
3. Use pagination controls (prev/next).
4. Confirm fixed page size behavior (50) with loading indicator during fetch.

Expected result:

- Archive list sorted by `archived_at DESC, updated_at DESC`.
- Page transitions are stable (no duplicate drift across adjacent pages).
- Empty state appears when no archived rows exist, with action back to History.

## 4) Validate unarchive flow

1. In Archive list, click `Unarchive` for a row.
2. Re-open History and Archive as needed.

Expected result:

- Item is removed from Archive.
- Item is visible again in default History.
- Duplicate clicks remain safe (idempotent behavior).

## 5) Validate search and edge behaviors

1. In Archive list, enter search query with exact-case expectation.
2. Verify filtering behavior for matching/non-matching text.
3. Attempt action with stale/missing ID via command console if available.

Expected result:

- Search is case-sensitive over transcript text fields.
- Missing-ID archive/unarchive returns clear error without UI crash.

## 6) Migration and regression checks

- Backend tests: `cargo test --manifest-path src-tauri/Cargo.toml`
- Frontend tests: `bun run test`
- Frontend lint: `bun run lint`
- Format check: `bun run format:check`

Migration-specific checks:

- Fresh install: schema includes `archived_at` and `updated_at` plus archive indexes.
- Upgrade install: migration applies without data loss; existing transcripts remain visible in History unless newly archived.
- Large list sanity: seed/simulate ~5k archived rows and verify Archive pagination remains responsive.

## Validation Record (2026-02-14)

- `cargo check --manifest-path src-tauri/Cargo.toml`: PASS
- `bunx vitest run src/components/settings/history/ArchiveSettings.test.tsx src/components/settings/history/HistorySettings.archive.test.tsx`: PASS
- `cargo test --manifest-path src-tauri/Cargo.toml history::tests -- --nocapture`: BLOCKED in this environment (`STATUS_ENTRYPOINT_NOT_FOUND` at test binary startup)
- `bun run tauri build`: PASS (MSI + NSIS bundles generated)
