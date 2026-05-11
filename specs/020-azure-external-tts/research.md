# Phase 0 Research — External Azure TTS Provider Settings

## Decision 1: Extend existing `TtsManager` with provider-specific synthesis adapters

- Decision: Keep one `speak()` orchestration path and branch only synthesis generation (`internal piper -> wav` vs `external remote -> wav/bytes`) before existing playback handling.
- Rationale: This directly satisfies “follow same path as internal TTS” while minimizing regression risk.
- Alternatives considered:
  - Add a separate external TTS manager and switch call sites (rejected: duplicates playback/error/event plumbing).
  - Replace existing internal flow entirely (rejected: out of scope and high risk).

## Decision 2: Store token API key in secure secret storage, not settings JSON

- Decision: Persist `token_api_key` in platform secure credential storage; persist only endpoint URLs in regular settings.
- Rationale: Protects secrets and aligns with clarified requirement.
- Alternatives considered:
  - Plaintext settings storage (rejected: secret exposure risk).
  - Non-persistent API key input each launch (rejected: poor debug usability).

## Decision 3: Token request contract uses `x-api-key` and in-memory token cache

- Decision: Acquire token with `x-api-key` header, cache token+expiry in memory for app session, refresh near expiry.
- Rationale: Matches provided token service contract and reduces repeated token latency/load.
- Alternatives considered:
  - Always fetch token per request (rejected: unnecessary latency/chattiness).
  - Persist token across restarts (rejected: token validity/security complexity).

## Decision 4: External response handling supports both stream and file payload shapes

- Decision: Treat external synthesis response as either streamed WAV bytes or downloadable WAV payload and normalize both into the same playback input expected by `play_audio_file`.
- Rationale: Spec requires acceptance of both stream/file response forms.
- Alternatives considered:
  - Support only one response mode (rejected: violates requirement).

## Decision 5: No implicit fallback and explicit cancellation semantics

- Decision: On external request failure, return actionable error and do not auto-fallback. On provider switch, cancel in-flight request and ignore canceled response audio.
- Rationale: Keeps provider behavior deterministic for debugging and avoids stale output race conditions.
- Alternatives considered:
  - Silent fallback to internal TTS (rejected by clarification).
  - Allow in-flight completion after switch (rejected: stale playback risk).

## Decision 6: Keep new UI scope inside debug settings and preserve i18n discipline

- Decision: Add a dedicated TTS provider block under debug settings with conditional external fields and translated strings.
- Rationale: Keeps feature scoped to requested debug surface and consistent with project i18n rules.
- Alternatives considered:
  - Add to general settings (rejected: outside requested scope).
  - Hardcode labels in JSX (rejected: violates lint/i18n expectations).

## Decision 7: Reuse existing QA question playback entry points

- Decision: Keep current QA-triggered TTS call sites (`maybe_speak_current_question_for_thread`, `maybe_speak_next_question_for_thread`) and route provider logic beneath `tts_manager.speak()`.
- Rationale: Preserves upstream QA behavior and limits modifications to TTS domain.
- Alternatives considered:
  - Introduce provider switching in QA action layer (rejected: spreads provider concerns outside TTS manager).

## Resolved Technical Context

- Language/runtime stack: resolved.
- Storage strategy for endpoints vs secrets: resolved.
- Token lifecycle and refresh strategy: resolved.
- External response normalization strategy: resolved.
- Cancellation/failure behavior: resolved.
- Debug UI scope and i18n constraints: resolved.

## Phase 6 Evidence Notes (SC-001..SC-005)

### SC-001 / SC-002 (debug provider controls and conditional config UI)

- Evidence: Focused Vitest suite passes for debug provider selector and conditional external settings visibility.
- Command: `bun run vitest --run src/components/settings/debug/DebugSettings.test.tsx src/test/settings-provider-mode.test.tsx`
- Result: 2 files, 6 tests passed.

### SC-003 / SC-003a (external token + synthesis flow with session token reuse)

- Evidence: Manager-level tests cover token reuse safety window and external payload normalization for stream/file response modes.
- Files: `src-tauri/src/managers/tts_tests.rs`.
- Runtime path includes `x-api-key` token fetch, bearer token synthesis call, and shared playback routing in `src-tauri/src/managers/tts.rs`.

### SC-004 (actionable failures, no implicit fallback)

- Evidence: External branch emits `tts-error` on token/synthesis/playback failures and returns error without internal fallback branch execution.
- Files: `src-tauri/src/managers/tts.rs` (external branch in `speak()`).

### SC-005 (provider switch cancellation)

- Evidence: Provider switch triggers cancellation via `update_tts_provider_settings` and emits `tts-playback-canceled`; stale request checks prevent canceled response playback.
- Files: `src-tauri/src/commands/tts.rs`, `src-tauri/src/managers/tts.rs`, `src-tauri/src/managers/tts_tests.rs`.

### Validation constraints observed on current Windows workstation

- `cargo test --manifest-path src-tauri/Cargo.toml` binary execution currently fails with `STATUS_ENTRYPOINT_NOT_FOUND` in this environment.
- Compile-level validation succeeded with `cargo test --manifest-path src-tauri/Cargo.toml --no-run`.
