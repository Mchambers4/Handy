# Data Model — External Azure TTS Provider Settings

## 1) TtsProviderMode

Represents active synthesis provider selection.

Fields:

- `mode` (enum: `internal | external`, required)
- `updated_at` (datetime/string, required)

Validation rules:

- Exactly one mode is active at any time.
- Default mode is `internal` unless user explicitly selects `external`.

State transitions:

- `internal -> external` (user selects external)
- `external -> internal` (user selects internal)

Behavioral constraints:

- Transition cancels in-flight playback request from previous mode.

---

## 2) ExternalTtsSettings

User-configured external endpoint settings and secret reference.

Fields:

- `token_endpoint` (string URL, required in external mode)
- `tts_endpoint` (string URL, required in external mode)
- `token_api_key_secret_ref` (string, required in external mode)
- `token_api_key_masked` (string display form, derived)
- `updated_at` (datetime/string, required)

Representation notes:

- Backend command response always returns an `external` object; individual fields are nullable.
- `token_api_key_secret_ref` is represented as OS secure-storage key (`handy.external_tts/token_api_key`) and is not returned to frontend.

Validation rules:

- Endpoints must be valid absolute URLs.
- Secret ref must resolve to a stored secret before external playback is allowed.
- In internal mode, missing external fields do not block internal playback.

Relationships:

- Used by `ExternalTokenSession` and `TtsPlaybackRequest` when `mode=external`.

---

## 3) ExternalTokenSession

Short-lived token cache entry used for external synthesis authorization.

Fields:

- `access_token` (string, required)
- `expires_at` (datetime/string, required)
- `issued_at` (datetime/string, required)
- `source_token_endpoint` (string URL, required)

Validation rules:

- Token considered reusable only when current time is before refresh threshold (`expires_at - safety_window`).
- Token is session-memory only and never persisted across app restarts.

Implementation notes:

- Safety window is 30 seconds before expiry.
- If upstream token payload does not provide expiry metadata, default lifetime is 10 minutes.

State transitions:

- `missing -> active` (token request success)
- `active -> refreshing` (near expiry)
- `refreshing -> active` (refresh success)
- `active|refreshing -> missing` (request failure/app restart)

---

## 4) TtsPlaybackRequest

Represents one question playback attempt regardless of provider.

Fields:

- `request_id` (string, required; format `tts-request-{counter}`)
- `text` (string, required, non-empty)
- `provider_mode` (enum, required)
- `status` (enum: `queued | tokenizing | synthesizing | playing | finished | failed | canceled`, required)
- `created_at` (datetime/string, required)
- `updated_at` (datetime/string, required)
- `error_code` (string, optional)
- `error_message` (string, optional)

Validation rules:

- `tokenizing` state applies only to external mode.
- `canceled` request must not transition to `playing`.
- `failed` state requires an error message.

State transitions:

- Internal: `queued -> synthesizing -> playing -> finished`
- External: `queued -> tokenizing -> synthesizing -> playing -> finished`
- Failure paths: `tokenizing|synthesizing|playing -> failed`
- Provider switch path: `queued|tokenizing|synthesizing -> canceled`

Implementation notes:

- Cancellation checks run before/after external token+synthesis and before playback.
- Provider switch cancellation emits `tts-playback-canceled` and clears active request ID.

---

## 5) ExternalSynthesisPayload

Normalized payload/metadata for remote synthesis call.

Fields:

- `text` (string, required)
- `authorization_token` (string, required)
- `response_mode` (enum: `stream | file`, derived)
- `content_type` (string, optional)

Validation rules:

- Must include non-empty token obtained from `ExternalTokenSession`.
- Response must resolve to playable WAV bytes before playback transition.

Relationships:

- Created from `TtsPlaybackRequest` in external mode.
- Produces WAV artifact consumed by shared playback path.

Implementation notes:

- Stream mode accepts audio content types (including WAV).
- File mode accepts JSON payload containing `file_url`, `audio_url`, or `url`.
