# Quickstart: Local TTS Question Playback

## Validation Results (2026-02-14)

- Frontend Phase 6 regression tests passed:
  - `bun run test src/components/model-selector/__tests__/ModelSelector.test.tsx src/components/llm-model-selector/__tests__/LlmModelSelector.test.tsx src/components/inbox/__tests__/InboxView.tts-nonvisual.test.tsx --run`
- Backend targeted TTS tests are implemented, but full `cargo test tts_tests -- --nocapture` execution is currently blocked in this environment by a transient file lock during build (`os error 32` on `resources/llama/ggml-base.dll`).
- Latency benchmarks (`SC-001`, `SC-002`) are gated and can be run locally when Piper/model prerequisites are available:
  - Set `HANDY_PIPER_LATENCY_BENCH=1`
  - Set `HANDY_PIPER_SMOKE_MODEL` to a valid local `.onnx` path

## 1) Preconditions

- Branch: `018-piper-tts-playback`
- Dependencies installed: `bun install`
- Tauri app runs locally: `bun run tauri dev`
- Piper binary available on PATH (or configured according to implementation)
- At least one valid Piper voice model available from the same governance catalog used by STT/LLM model flows

## 2) Model Setup Validation

1. Open app and reveal footer model controls (if gated by debug mode, enable debug mode first).
2. Open TTS model selector in the bottom status area.
3. Verify installed and downloadable voice entries are displayed.
4. Start a model download and confirm progress updates.
5. Select downloaded model.
6. Restart app and verify:
   - selected TTS model persists
   - `tts_enabled` remains `false` by default until explicitly enabled

## 3) Hotkey-Only Playback Validation

1. Explicitly enable TTS.
2. Start Q&A via hotkey (`Ctrl+Space` configured flow).
3. Confirm current active question is spoken once and UI visuals do not change.
4. Submit answer to current question.
5. Confirm next generated question is spoken automatically.

## 4) Session Lock & Isolation Validation

1. In a hotkey-started Q&A session, switch interaction to mouse.
2. Confirm audio mode behavior does not change mid-session.
3. End session and open a Q&A thread via UI click.
4. Confirm no automatic question playback occurs.

## 5) Queue/Overlap Validation

1. Trigger scenario where another question-related trigger occurs during ongoing speech.
2. Confirm current question audio finishes first.
3. Confirm next-question audio starts only after answer submission and next-question transition.

## 6) Failure Tolerance Validation

1. Simulate Piper execution failure (missing binary/path/intentional error).
2. Confirm `tts-error` is emitted/logged.
3. Confirm Q&A flow continues and does not block answer progression.

## 7) Smoke Test (Automated)

- Execute TTS smoke test suite with local real Piper enabled.
- Assert:
  - WAV file is produced for a known input phrase
  - file size > 0
  - temp file cleanup occurs
  - subprocess exits or remains supervised as designed

## 8) Regression Checks

- Validate STT model selection/download flow still works.
- Validate LLM model selection/download flow still works.
- Validate non-TTS Q&A and normal transcription flows remain unchanged.
