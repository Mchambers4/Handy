# Data Model

## LocalLlmHelloSettings

- **Fields**:
  - `model_path` (string, required): Absolute path to the GGUF model file.
  - `max_tokens` (number, default 64): Maximum number of tokens to generate.
  - `temperature` (number, default 0.2): Low-randomness generation control.
  - `top_p` (number, default 0.9): Nucleus sampling threshold.
- **Validation**:
  - `model_path` must be a non-empty, existing file path.
  - `max_tokens` must be between 1 and 256 for hello-world.
  - `temperature` must be between 0.0 and 1.0.
  - `top_p` must be between 0.0 and 1.0.

## LocalLlmHelloRun

- **Fields**:
  - `id` (string): Unique invocation ID.
  - `prompt` (string): Prompt used for this run.
  - `status` (enum: `running`, `succeeded`, `failed`).
  - `output_text` (string, nullable): Generated text on success.
  - `tokens_generated` (number, nullable).
  - `elapsed_ms` (number, nullable).
  - `error_message` (string, nullable).
  - `started_at` (timestamp).
  - `finished_at` (timestamp, nullable).
- **State transitions**:
  - `running` -> `succeeded` when generation completes successfully.
  - `running` -> `failed` on model load or inference error.

## LocalLlmHelloLogEntry

- **Fields**:
  - `timestamp` (timestamp).
  - `model_path` (string).
  - `load_status` (enum: `success`, `failure`).
  - `tokens_generated` (number, nullable).
  - `elapsed_ms` (number, nullable).
  - `message` (string, optional).
