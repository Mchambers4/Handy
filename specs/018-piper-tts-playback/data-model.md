# Data Model: Local TTS Question Playback

## Entity: TtsModelInfo

Represents a voice model candidate visible in the selector.

Fields:

- `id` (string, required, unique)
- `display_name` (string, required)
- `language` (string, required)
- `installed` (boolean, required)
- `downloading` (boolean, required)
- `download_url` (string|null)
- `integrity_reference` (string|null, policy-defined checksum/signature reference)
- `model_path` (string|null, local resolved path when installed)

Validation rules:

- `id` must match catalog identifier format used by existing model managers.
- `download_url` must be absent for local-only entries and present for downloadable entries.
- `model_path` must exist when `installed=true`.

Relationships:

- Selected by `TtsPlaybackPreference.selected_model_id`.

## Entity: TtsPlaybackPreference

Persistent user preference for whether TTS is active and which model is selected.

Fields:

- `tts_enabled` (boolean, required, default `false`)
- `selected_model_id` (string|null)
- `model_unload_timeout_seconds` (u64|null)

Validation rules:

- `tts_enabled` defaults to `false` and is only changed via explicit user action.
- `selected_model_id`, when present, must reference an existing catalog model.

Relationships:

- Used by `TtsPlaybackAttempt` eligibility checks.

## Entity: QaSessionAudioMode

Session-scoped gate determining whether Q&A question playback is allowed.

Fields:

- `thread_id` (string, required)
- `audio_mode` (enum: `hotkey_enabled`, `ui_disabled`, required)
- `locked_at_session_start` (boolean, always `true`)

Validation rules:

- Mode is set exactly once when session starts.
- Mode cannot change until a new session is created.

Relationships:

- Checked by `TtsPlaybackAttempt` trigger policy.

## Entity: TtsPlaybackAttempt

One attempt to speak a single question.

Fields:

- `attempt_id` (string/uuid, required)
- `thread_id` (string, required)
- `question_text` (string, required)
- `question_origin` (enum: `session_entry`, `post_answer_next_question`)
- `status` (enum: `queued`, `started`, `finished`, `failed`, `skipped`)
- `queued_at` (timestamp)
- `started_at` (timestamp|null)
- `finished_at` (timestamp|null)
- `error_message` (string|null)
- `temp_audio_path` (string|null)

Validation rules:

- `status=queued` requires `queued_at`.
- `status=started` requires `started_at`.
- Terminal states (`finished`, `failed`, `skipped`) require `finished_at`.
- If `temp_audio_path` is set, cleanup must clear it before terminal completion returns.

Relationships:

- Depends on `TtsPlaybackPreference` and `QaSessionAudioMode`.
- Emits lifecycle events consumed by frontend status UI.

## State Transitions

### `QaSessionAudioMode`

- Session start via hotkey -> `hotkey_enabled`
- Session start via UI click -> `ui_disabled`
- No mid-session transition permitted

### `TtsPlaybackAttempt`

- `queued` -> `started` -> `finished`
- `queued` -> `started` -> `failed`
- `queued` -> `skipped` (if eligibility fails before start)

### Trigger policy summary

- `session_entry` attempt is created when current question becomes active and mode is `hotkey_enabled`.
- `post_answer_next_question` attempt is created only after answer submission advances to next question.
- Overlap handling: current `started` attempt runs to terminal state before a queued post-answer attempt starts.
