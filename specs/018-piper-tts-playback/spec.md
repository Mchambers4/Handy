# Feature Specification: Local TTS Question Playback

**Feature Branch**: `[018-piper-tts-playback]`  
**Created**: 2026-02-13  
**Status**: In Progress  
**Input**: User description: "Local TTS via Piper (Audio Question Playback)"

## Clarifications

### Session 2026-02-13

- Q: How should overlapping playback triggers be handled when a new question event occurs while audio is already playing? → A: Queue playback, finish current question audio first, and only play next-question audio after the user answers the current question.
- Q: Should TTS be enabled automatically after selecting/installing a voice model? → A: No. Keep TTS disabled by default; officer must explicitly enable it.
- Q: What source/trust standard should govern TTS model downloads and validation? → A: Follow the same standard used for STT and LLM models.
- Q: Can Q&A audio mode change mid-session based on interaction method? → A: No. Lock audio mode at Q&A session start; only a new session may change it.

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Enable and select a local voice (Priority: P1)

As an officer, I can see available voice models, download one, and select it from the existing bottom status area so question audio can be enabled for my workflow.

**Why this priority**: Without an installed and selected voice, no question playback can happen.

**Independent Test**: Can be fully tested by opening the status bar model selector, downloading a voice, selecting it, restarting the app, and confirming the same voice remains selected.

**Acceptance Scenarios**:

1. **Given** no voice model is installed, **When** the officer opens the voice selector, **Then** available models are shown with a way to download them.
2. **Given** at least one voice model is installed, **When** the officer selects a model, **Then** the selected model is saved and remains selected in a new app session.

---

### User Story 2 - Hear current question on hotkey entry (Priority: P1)

As an officer, when I enter Q&A using the keyboard hotkey, the currently active question is read aloud once so I can respond without needing to read the screen first.

**Why this priority**: This is the primary user value: immediate hands-on question playback during operational use.

**Independent Test**: Can be fully tested by entering Q&A with the hotkey and verifying the active question is spoken once while the visual UI remains unchanged.

**Acceptance Scenarios**:

1. **Given** TTS is enabled and a voice is selected, **When** the officer enters Q&A with the hotkey, **Then** the current question is spoken once within the SC-001 latency threshold and the visual UI state does not change.
2. **Given** no voice is selected or TTS is disabled, **When** the officer enters Q&A with the hotkey, **Then** Q&A proceeds normally without blocking and without question audio.

---

### User Story 3 - Continue playback only in hotkey audio mode (Priority: P2)

As an officer, after answering one question in a hotkey-started Q&A session, each newly generated next question is also read aloud; if Q&A was entered by clicking in the UI, no audio is played.

**Why this priority**: Ensures audio assistance follows the intended operational flow while preventing unwanted playback during manual UI navigation.

**Independent Test**: Can be fully tested by running two sessions: one started via hotkey (audio plays for current and next questions) and one started via mouse click (no audio at any point).

**Acceptance Scenarios**:

1. **Given** a Q&A session started via hotkey with TTS enabled and a selected voice, **When** the next question is generated after an answer, **Then** that next question is spoken automatically.
2. **Given** a Q&A session entered via mouse click, **When** questions become active or next questions are generated, **Then** no question audio is played.

### Edge Cases

- A question becomes active while no model is installed: the system skips playback and continues Q&A without interruption.
- Voice playback fails for a specific question: the system reports a non-blocking error and continues Q&A flow.
- Officer switches interaction method mid-session (hotkey to click or click to hotkey): audio behavior does not change until a new Q&A session starts.
- Device output is unavailable at playback time: question audio is skipped for that attempt and the user can continue answering.
- A new question-related trigger appears while current audio is still playing: current audio is allowed to finish, and next-question audio waits for the post-answer transition event.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: System MUST provide a voice model selector in the existing bottom status bar pattern used for model selection.
- **FR-002**: System MUST show both installed voice models and downloadable voice models in that selector.
- **FR-003**: System MUST allow officers to download voice models for offline use and indicate download progress/status.
- **FR-003a**: System MUST apply the same model source, trust, and integrity-validation standard used by existing STT and LLM model management flows.
- **FR-003b**: System MUST restrict TTS downloads to application-defined model catalog entries (no user-supplied model URLs in v1) and enforce the same integrity-check path used by existing STT/LLM model download flows.
- **FR-004**: System MUST persist the selected voice model and TTS enabled/disabled state across application restarts.
- **FR-004a**: System MUST default TTS to disabled until an officer explicitly enables it.
- **FR-005**: System MUST read the active Q&A question aloud exactly once when Q&A is entered through the configured hotkey and playback preconditions are met.
- **FR-006**: System MUST automatically read each newly generated next question in the same hotkey-started Q&A session only after the officer submits an answer and the next question becomes active, while playback preconditions remain met.
- **FR-007**: System MUST NOT trigger Q&A question playback for sessions entered via mouse/UI click.
- **FR-007a**: System MUST lock Q&A session audio mode at session start; mode MUST NOT change mid-session based on subsequent interaction method.
- **FR-008**: System MUST preserve existing visual UI behavior during playback (no additional visual flow changes beyond status updates).
- **FR-009**: System MUST emit frontend-consumable status events for model state changes, download progress, playback start/finish, and playback errors.
- **FR-010**: System MUST ensure playback failures are non-blocking and do not prevent officers from continuing Q&A.
- **FR-011**: System MUST keep all question text processing and playback local to the device (no mandatory network dependency for speaking installed voices).
- **FR-012**: System MUST remove temporary audio artifacts after playback is completed or aborted.
- **FR-013**: System MUST apply non-interrupting playback concurrency: if question audio is already in progress, that audio completes first, and any eligible subsequent playback request is queued.

### Key Entities _(include if feature involves data)_

- **TTS Voice Model**: A selectable local voice package with identity, language, installation status, and availability metadata.
- **TTS Playback Preference**: User-level settings for whether TTS is enabled and which voice model is selected.
- **Q&A Session Mode**: A session-start decision (hotkey = audio-eligible, UI click = audio-ineligible) that remains immutable for the lifetime of that Q&A session.
- **Playback Attempt**: A single request to speak one question, including lifecycle states (queued, started, finished, failed) and cleanup outcome.

## Assumptions

- The existing bottom status bar has room for one additional model selector entry that follows current interaction conventions.
- Available voice models and their metadata can be retrieved from a predefined catalog and downloaded when internet is available.
- TTS model distribution and validation follow the same governance path already established for STT/LLM models.
- If TTS prerequisites are not met (disabled, no selected model, playback error), Q&A continues silently without retry loops in v1.
- Installing or selecting a voice model does not implicitly enable TTS.
- "Immediately" for user experience purposes is concretely defined by SC-001 and SC-002 latency thresholds.

## Model Governance Baseline

- In v1, TTS model download sources are limited to app-defined catalog entries only.
- User-supplied download URLs are out of scope for v1.
- Integrity validation follows the same verification path already used for STT/LLM model download flows.

## Dependencies

- Availability of at least one compatible local voice model package per supported language target.
- Existing Q&A flow emits reliable "question became active" and "next question generated" lifecycle points.
- Existing local audio output capability remains available for short playback.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: In user acceptance testing, at least 95% of hotkey-started Q&A entries play the active question once within 1.5 seconds of entry.
- **SC-002**: In user acceptance testing, at least 95% of next-question transitions in hotkey-started sessions begin playback within 0.5 seconds of the next question appearing.
- **SC-003**: In regression testing, 100% of mouse/UI-click Q&A entries produce no automatic question playback.
- **SC-004**: In persistence testing, selected voice model and TTS enabled state are retained after restart in 100% of tested restart cycles.
- **SC-005**: In reliability testing, playback failures do not block Q&A continuation in 100% of simulated error cases.

## Feature Notes (Implementation)

- Added local Piper-backed TTS model catalog/download/select flow with persisted TTS settings and default `tts_enabled=false`.
- Added hotkey-only current-question playback trigger and immutable per-session audio mode lock (`hotkey_enabled` vs `ui_disabled`).
- Added post-answer next-question autoplay gating only for hotkey-started sessions, with queue-first playback ordering.
- Added speaking lifecycle/error event emissions and non-blocking failure behavior for TTS playback attempts.

## Release Checklist Notes

- Verified frontend non-regression coverage for STT/LLM selectors and inbox non-visual behavior during TTS lifecycle events.
- Added backend smoke/failure/latency-oriented TTS tests, including gated latency benchmarks for SC-001 and SC-002.
- Quickstart now includes validation command results and environment caveat for current Windows build lock condition.
