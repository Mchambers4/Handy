# Phase 0 Research: Local TTS Question Playback

## Decision 1: Introduce a dedicated backend `TtsManager`

- Decision: Implement TTS as a dedicated manager under `src-tauri/src/managers/tts.rs`, owned in Tauri state and invoked from existing Q&A/action flow.
- Rationale: Existing STT and LLM features use manager-centric lifecycle and event orchestration, which keeps ownership, shutdown, and error boundaries explicit.
- Alternatives considered:
  - Inline subprocess calls from `actions.rs` (rejected: logic scattering and weaker lifecycle control)
  - Frontend-triggered TTS process orchestration (rejected: backend-only subprocess and filesystem concerns)

## Decision 2: Reuse current model management governance standard

- Decision: TTS model sourcing, trust, and integrity checks follow the same policy path used by existing STT/LLM model managers.
- Rationale: Specification clarification requires parity with current model governance; this avoids introducing a parallel trust policy.
- Alternatives considered:
  - Open arbitrary URL input (rejected: inconsistent trust model)
  - New stricter signature-only policy unique to TTS (rejected for v1 scope drift)

## Decision 3: Session-locked hotkey audio mode

- Decision: Audio eligibility is determined at Q&A session start and remains immutable for that session.
- Rationale: Prevents ambiguous behavior when users switch interaction methods mid-session and matches clarified requirements.
- Alternatives considered:
  - Dynamic mode switching mid-session (rejected: unpredictable user experience)
  - Global app-level audio mode independent of session source (rejected: violates hotkey-only activation intent)

## Decision 4: Queue policy for overlapping question playback

- Decision: If current question audio is playing, finish it; only trigger next-question playback after answer submission and next-question transition.
- Rationale: Ensures question/answer conversational sequence integrity and avoids stale interruptions.
- Alternatives considered:
  - Interrupt current playback with newest question (rejected by clarification)
  - Ignore subsequent triggers while speaking (rejected: can skip required next question readout)

## Decision 5: File-based Piper output with managed cleanup

- Decision: Piper writes question speech to a temp WAV file; app plays it via existing playback utility and deletes temp artifacts on completion/failure.
- Rationale: Matches Piper CLI behavior and keeps integration incremental with existing playback path.
- Alternatives considered:
  - Stream raw PCM directly from Piper stdout (rejected for v1 complexity)
  - Persist generated audio files for replay (rejected: unnecessary storage/privacy footprint)

## Decision 6: Windows subprocess must run without visible console

- Decision: Use Windows `CREATE_NO_WINDOW` process flag for Piper subprocess startup.
- Rationale: Existing local LLM subprocess handling already avoids visible console flashes; this preserves UX consistency.
- Alternatives considered:
  - Default process creation flags (rejected: visible console windows)

## Decision 7: Smoke testing strategy with local-real and CI-mock modes

- Decision: Provide a smoke test path that validates WAV output and cleanup; run with real Piper in local environments and mock binary in CI behind env flag.
- Rationale: Balances confidence in subprocess integration with deterministic CI execution.
- Alternatives considered:
  - Real Piper required in CI (rejected: unstable infra dependency)
  - No subprocess smoke test (rejected: insufficient integration confidence)
