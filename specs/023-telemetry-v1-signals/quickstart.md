# Quickstart — BP Notes Diagnostic Logging Signals (Telemetry v1)

## Prerequisites
- Install dependencies: `bun install`
- Feature branch: `023-telemetry-v1-signals`
- Build toolchain available for Tauri/Rust

## 1) Start app and open logs view
1. Run: `bun run tauri dev`
2. Open the existing Logs destination in settings/debug UI.

Expected:
- Logs interface loads and can render telemetry entries.
- Level/stage/outcome filters are visible.

## 2) Validate canonical envelope and enums
1. Trigger actions across UI, audio, ASR, persistence, LLM, TTS, sync, and system flows.
2. Inspect emitted events via logs detail panel or query interface.

Expected:
- Every event includes required envelope fields.
- `level`, `stage`, and `outcome` values always match closed Telemetry v1 enums.

## 3) Validate privacy constraints
1. Trigger errors and normal flows that may carry contextual metadata.
2. Inspect event payloads.

Expected:
- No transcript text, Q&A content, prompts, full paths, or identity fields in logs.
- Context only contains allowlisted keys; unknown keys are absent.
- Long context values are truncated.

## 4) Validate retention and restart continuity
1. Emit enough events to exceed capacity.
2. Restart app and reopen logs view.

Expected:
- Oldest records are evicted first when capacity is exceeded.
- Bounded logs remain available after restart.

## 5) Validate deterministic ordering and grouping
1. Generate concurrent or near-simultaneous events in same session.
2. View grouped timeline and export a selected session.

Expected:
- View ordering and export ordering are deterministic by `ts` then ingestion sequence.
- Session groups collapse/expand without losing filter state.
- Export file is pretty-printed JSON array.

## 6) Validate query interface behavior
1. Query events with combinations of `since_ts`, `level`, `stage`, `session_id`, `limit`.

Expected:
- Filters apply correctly (OR within sets, AND across groups).
- Returned set is deterministic and bounded by limit.

## Verification Commands
- Backend checks: `cargo test --manifest-path src-tauri/Cargo.toml`
- Frontend checks: `bun run test`
- Lint checks: `bun run lint`
- Type checks: `bunx tsc --noEmit`
