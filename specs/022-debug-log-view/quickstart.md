# Quickstart — In-App Debug Log View

## Prerequisites

- Install dependencies: `bun install`
- Work from branch: `022-debug-log-view`
- Use debug-capable app run mode

## 1) Run app in debug mode and open Logs

1. Start app: `bun run tauri dev`
2. Ensure debug mode is enabled.
3. Confirm sidebar contains a Logs icon/entry.
4. Open Logs view.

Expected result:

- Logs destination is visible only when debug mode is active.
- Logs view opens with feed and filter controls.

## 2) Validate live scrolling feed

1. Trigger actions that generate diagnostic events.
2. Keep Logs view open while events are emitted.

Expected result:

- New rows appear without manual refresh.
- Feed remains scrollable and readable.

## 3) Validate severity filtering

1. Emit events across `debug`, `info`, `warn`, `error`.
2. Select one severity, then multiple severities.

Expected result:

- Single selection shows matching rows only.
- Multiple selections apply OR matching within severity set.

## 4) Validate tag filtering and taxonomy

1. Emit events across multiple approved tags.
2. Select one tag, then multiple tags.

Expected result:

- Tag filters show only taxonomy-approved tags in one flat list.
- Multiple tag selection applies OR matching within tag set.

## 5) Validate combined filter semantics

1. Select multiple severities and multiple tags simultaneously.

Expected result:

- Result set uses AND across severity-vs-tag groups.
- No-match state appears clearly when intersection is empty.

## 6) Validate retention and eviction behavior

1. Confirm session feed starts empty after app restart.
2. Generate enough events to exceed configured buffer capacity.

Expected result:

- Logs are not persisted across restart.
- Oldest events are evicted first when capacity is reached; newest events remain visible.

## 7) Validation commands

- Backend checks: `cargo test --manifest-path src-tauri/Cargo.toml`
- Frontend tests: `bun run test`
- Frontend lint: `bun run lint`
- Build validation: `bun run tauri build`

## Validation Record (2026-02-15)

- `cargo check --manifest-path src-tauri/Cargo.toml`: PASS
- `bunx tsc --noEmit`: PASS
- Bindings verification in `src/bindings.ts`:
  - `getDebugLogsSnapshot`: present
  - `getDebugLogTaxonomy`: present
  - `subscribeDebugLogs`: present
  - `DebugLogsSnapshot`/`DiagnosticEvent` types: present

## Known Limitations

- Phase 6 verification in this pass used compile/type and bindings checks; full end-to-end UI validation still requires interactive run-through in debug mode.
- Quickstart command list still includes broader test/lint/build commands that were not all executed in this implementation pass.
