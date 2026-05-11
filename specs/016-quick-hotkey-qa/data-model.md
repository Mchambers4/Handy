# Data Model: Quick Hotkey Q&A Entry

## Entities

### Hotkey Interaction

Represents one press/release cycle for the transcribe binding.

- **Fields**
  - `binding_id` (string, e.g. `transcribe`)
  - `pressed_at_ms` (integer, monotonic timestamp)
  - `released_at_ms` (integer, monotonic timestamp)
  - `duration_ms` (integer)
  - `classification` (enum: `quick_tap` | `hold`)

- **Validation Rules**
  - `released_at_ms` must be >= `pressed_at_ms`.
  - `classification=quick_tap` when `duration_ms <= 250`.
  - `classification=hold` when `duration_ms > 250`.

### Needs-Attention Target

Represents the first eligible incident for Q&A entry.

- **Fields**
  - `recording_id` (number)
  - `qa_thread_id` (string)
  - `qa_status` (string, expected `needs_answer`)
  - `queue_rank` (integer)

- **Validation Rules**
  - Target must come from existing needs-attention queue ordering.
  - `qa_thread_id` must exist and map to a known QA thread.

### Interview Activation Request

Represents backend-to-frontend request to mirror Answer Questions flow.

- **Fields**
  - `recording_id` (number)
  - `qa_thread_id` (string)
  - `source` (enum: `quick_hotkey_tap`)
  - `requested_at_ms` (integer)

- **Validation Rules**
  - Request only emitted for `quick_tap` interactions.
  - Request must not be emitted when no target exists.
  - Request must not be emitted while active recording is true.

## Relationships

- `Hotkey Interaction` may resolve to zero or one `Needs-Attention Target`.
- `Interview Activation Request` references exactly one `Needs-Attention Target`.

## State Transitions

### Hotkey Interaction

- `Pressed` -> `Released` -> `Classified`

### Quick Tap Orchestration

- `Classified(quick_tap)` -> `GuardChecks`
- `GuardChecks(no target or recording active)` -> `NoOp`
- `GuardChecks(pass)` -> `FocusWindow` -> `EmitInterviewActivationRequest`

### Hold Recording Path

- `Classified(hold)` -> existing push-to-talk `start on press` / `stop on release` flow
