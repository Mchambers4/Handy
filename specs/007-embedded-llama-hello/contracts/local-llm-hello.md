# Contract: Local LLM Hello World

## Tauri Command: run_local_llm_hello

**Purpose**: Run a hello-world completion using the embedded local LLM and return the output.

### Request

```json
{
  "prompt": "Say hello from embedded llama.cpp in one sentence."
}
```

- `prompt` is optional; when omitted, the default hello-world prompt is used.

### Success Response

```json
{
  "status": "ok",
  "data": {
    "text": "Hello from embedded llama.cpp in one sentence.",
    "tokens_generated": 32,
    "elapsed_ms": 842
  }
}
```

### Error Response

```json
{
  "status": "error",
  "error": "Model path not set or does not exist."
}
```

### Side Effects / Logging

- Logs `model_path`, `load_status`, `tokens_generated`, and `elapsed_ms`.
