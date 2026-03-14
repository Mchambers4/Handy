# Quickstart — First-Run Model Provisioning Gate

## Implementation Phases

- Phase 1: Setup shared infrastructure (types, i18n, docs)
- Phase 2: Foundational backend orchestration and commands
- Phase 3: User Story 1 (first-run blocking provisioning gate)
- Phase 4: User Story 2 (startup self-healing for missing/corrupt models)
- Phase 5: User Story 3 (failure details and retry)
- Phase 6: Polish and measurable outcome validation

## Prerequisites

- Install dependencies: `bun install`
- Ensure required dev model prerequisite exists (VAD):
  - `src-tauri/resources/models/silero_vad_v4.onnx`
- Run from repository root on branch `019-model-provisioning-gate`.

## 1) Validate clean-start provisioning gate

1. Remove local model artifacts from app data directories for STT, LLM, and TTS.
2. Start app: `bun run tauri dev`
3. Confirm app shows provisioning gate instead of main settings UI.
4. Confirm 3 category rows appear with lifecycle states and progress updates.
5. Confirm automatic transition to main app only when all categories are `Ready`.

Expected result:

- Gate blocks app until all categories ready.
- No dropdown model selection is shown in production mode.

## 2) Validate ready-path bypass

1. Relaunch app without deleting models.
2. Confirm startup bypasses provisioning gate.

Expected result:

- Main app loads directly.
- Startup does not re-provision valid installed models.

## 3) Validate self-healing for missing model

1. Delete one installed category directory (for example TTS model directory).
2. Relaunch app.

Expected result:

- Provisioning gate reappears.
- Only missing/invalid category is repaired; already ready categories remain ready.
- App transitions to main view after all categories ready.

## 4) Validate failure and retry

1. Simulate offline or invalid download access.
2. Launch app and observe provisioning failure.
3. Open detail view and verify error context/log path surfaced.
4. Restore connectivity and click Retry.

Expected result:

- Category enters `Failed` state with actionable details.
- Retry re-queues failed category and provisioning can complete.

## 5) Validate debug dropdown constraints

1. Launch app with `debug_mode=false`.
2. Confirm footer model dropdown controls are hidden.
3. Toggle debug mode (`Ctrl+Shift+D` or `Cmd+Shift+D`).
4. Confirm dropdown controls become visible only in debug mode.

Expected result:

- Debug selectors remain debug-only and unchanged in behavior.

## 6) Regression test commands

- Backend tests: `cargo test --manifest-path src-tauri/Cargo.toml`
- Frontend tests: `bun run test`
- Optional formatting/lint:
  - `bun run lint`
  - `bun run format:check`

Verification notes:

- On Windows, run `scripts/kill-llama-lockers.ps1` before backend regressions to release stale `ggml-base.dll` locks.
- If backend tests fail with `STATUS_ENTRYPOINT_NOT_FOUND`, run frontend regressions and record backend runtime blocker details in `research.md`.
- Frontend regression command used for this feature: `bun run vitest run src/test src/components/footer/Footer.test.tsx src/components/llm-model-selector/__tests__/LlmModelSelector.test.tsx src/components/tts-model-selector/__tests__/TtsModelSelector.test.tsx`

## 7) Measurable outcomes procedure (SC-001..SC-005)

1. Reset metrics capture before each measurement batch:

- `pwsh ./scripts/ci/provisioning-metrics.ps1 -Reset -Summary`

2. Execute each scenario in sections 1-5 for at least 10 runs and record each run:

- Example pass: `pwsh ./scripts/ci/provisioning-metrics.ps1 -Scenario SC-003 -Outcome pass -Mode manual -Notes "deleted TTS folder, repaired on restart"`
- Example fail: `pwsh ./scripts/ci/provisioning-metrics.ps1 -Scenario SC-004 -Outcome fail -Mode manual -Notes "offline retry still failed"`

3. After recording runs, generate aggregate status:

- `pwsh ./scripts/ci/provisioning-metrics.ps1 -Summary`

4. Capture the scenario totals, pass rates, and threshold comparison (SC-001..SC-005) in `research.md`.
5. Attach the exact frontend and backend regression command outputs used for that measurement run.
