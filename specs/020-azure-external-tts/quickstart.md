# Quickstart — External Azure TTS Provider Settings

## Prerequisites

- Install dependencies: `bun install`
- Ensure existing local TTS setup is healthy for internal mode baseline.
- Run from branch `020-azure-external-tts`.

## Implementation Task References

- Phase 1 (Setup): T001-T006
- Phase 2 (Foundational): T007-T015
- Phase 3 (US1): T016-T022
- Phase 4 (US2): T023-T031
- Phase 5 (US3): T032-T045
- Phase 6 (Polish): T046-T051

## 1) Validate debug-surface provider controls

1. Start app: `bun run tauri dev`
2. Enable debug mode if needed (`Ctrl+Shift+D` / `Cmd+Shift+D`).
3. Open Debug settings section.
4. Confirm TTS provider block is visible with internal/external selector.
5. Select `internal` and verify external fields are hidden.
6. Select `external` and verify `token endpoint`, `token API key`, and `tts endpoint` fields appear.

Expected result:

- Provider mode toggles immediately.
- Conditional visibility matches selected mode.

## 2) Validate secure key persistence behavior

1. In external mode, enter token API key and endpoint values.
2. Save settings and restart app.
3. Reopen debug settings.
4. Optionally inspect provider snapshot using command wrapper (`getTtsProviderSettings`) from frontend debug tooling.

Expected result:

- Provider mode and endpoint values persist.
- Token API key is masked in UI.
- Raw API key is not present in plain settings payload output.

## 3) Validate external playback happy path

1. Configure valid token endpoint and TTS endpoint.
2. Trigger a QA question playback event (same flow used for internal TTS).
3. Observe playback events/logs and audible output.

Expected result:

- Token call occurs before synthesis call.
- Playback completes through existing TTS playback path.
- Either stream or file-form response is accepted.

## 4) Validate failure semantics (no fallback)

1. Keep external mode selected.
2. Force token failure (invalid key) or TTS failure (invalid endpoint).
3. Trigger playback.

Expected result:

- Actionable error appears.
- App does not crash/hang.
- No implicit fallback to internal audio playback.

## 5) Validate provider-switch cancellation

1. Trigger external playback with a delayed upstream response.
2. Switch provider mode before response completes.

Expected result:

- In-flight request is canceled.
- Canceled request audio is not played.
- New requests use the newly selected provider.

## 6) Regression commands

- Frontend tests: `bun run test`
- Backend tests: `cargo test --manifest-path src-tauri/Cargo.toml`
- Focused frontend regression: `bun run vitest --run src/components/settings/debug/DebugSettings.test.tsx src/test/settings-provider-mode.test.tsx`
- Focused backend manager regression: `cargo test --manifest-path src-tauri/Cargo.toml managers::tts_tests::`
- If local runtime blocks test binary execution (e.g., Windows DLL entrypoint issues), run compile-only validation: `cargo test --manifest-path src-tauri/Cargo.toml --no-run`
- Optional lint/format checks:
  - `bun run lint`
  - `bun run format:check`

## Success Criteria Mapping

- SC-001 / SC-002: validated in section 1.
- SC-003 / SC-003a: validated in section 3 with repeated requests per session.
- SC-004: validated in section 4.
- SC-005: compare internal-mode playback success pre/post change in regression runs.
