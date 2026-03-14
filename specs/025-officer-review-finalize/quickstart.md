# Quickstart — Officer Review & Finalize Workflow

## Prerequisites

- Install dependencies: `bun install`
- Active branch: `025-officer-review-finalize`
- Database reset path available for migration verification in local dev profile

## 1) Start app and open Recordings detail

1. Run: `bun run tauri dev`
2. Open an existing history entry with transcript and follow-up Q&A.

Expected:

- Review layout order is Transcript → Follow-Up Q&A → Draft Report.
- Updated officer-facing labels are visible.

## 2) Validate draft generation and version creation

1. Click `Update Draft`.
2. Open `View Versions` selector.

Expected:

- New report version is created as `draft`.
- Version appears as newest item (`Version N`) at top.

## 3) Validate manual editing and explicit save

1. Edit draft content in the Draft Report editor.
2. Confirm dirty indicator/unsaved state appears.
3. Click `Save Draft`.

Expected:

- A new manual draft version is created.
- Unsaved state clears.
- Prior versions remain unchanged.

## 4) Validate historical version safety

1. Select an older version from `View Versions`.
2. Confirm it loads read-only by default.
3. Click `Make Editable Copy`.

Expected:

- Original historical version remains unchanged.
- New editable draft version is created and selected.

## 5) Validate finalize behavior

1. With editable draft selected, click `Finalize Report`.
2. Re-open versions list.

Expected:

- Finalize creates a **new** `final` version.
- Selected final version is read-only.
- Source draft remains in history.

## 6) Validate pass-on send behavior

1. Confirm `Send Pass-On` is disabled before a final exists.
2. After finalization, click `Send Pass-On`.

Expected:

- Command returns queued status.
- UI shows queued toast/status.
- Duplicate send is disabled while queued.

## 7) Validate copy actions

1. Select a known version.
2. Click `Copy for RMS` and inspect clipboard.
3. Click `Copy Full Report (with Q&A)` and inspect clipboard.

Expected:

- `Copy for RMS` includes selected version content only.
- `Copy Full Report (with Q&A)` includes transcript + follow-up Q&A + selected version content.

## Suggested Verification Commands

- Backend compile: `cargo check --manifest-path src-tauri/Cargo.toml`
- Backend targeted tests: `cargo test --manifest-path src-tauri/Cargo.toml report_versions_pass_on -- --nocapture`
- Frontend targeted tests: `bunx vitest run src/test/history/reviewUpdateDraftVersioning.test.tsx src/test/history/passOnStatusFlow.test.tsx --reporter=verbose`
- Lint/typecheck: `bun run lint` and `bunx tsc --noEmit`

## Minimum Acceptance Verification

- Migration creates `report_versions` table and indexes.
- Version numbers increment per `history_entry_id`.
- Finalize creates a new final version.
- List/get return correct statuses and newest-first ordering.

## Verification Notes (2026-02-28)

- ✅ Frontend: `reviewUpdateDraftVersioning` and `passOnStatusFlow` tests pass.
- ✅ Type safety: `bunx tsc --noEmit` passes.
- ✅ Backend compile: `cargo check --manifest-path src-tauri/Cargo.toml` passes.
- ⚠️ Backend runtime tests are blocked in this environment by Windows `STATUS_ENTRYPOINT_NOT_FOUND` during `cargo test` execution, despite successful compile.
