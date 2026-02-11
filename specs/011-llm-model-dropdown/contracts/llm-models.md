# Contract: LLM Model Management

## Tauri Command: get_available_llm_models

**Purpose**: List all LLM GGUF models with download status.

### Success Response

```json
{
  "status": "ok",
  "data": [
    {
      "id": "llama-3.2-3b-instruct-q5_k_m",
      "name": "Llama-3.2-3B-Instruct-Q5_K_M",
      "filename": "Llama-3.2-3B-Instruct-Q5_K_M.gguf",
      "url": "https://huggingface.co/QuantFactory/Llama-3.2-3B-Instruct-GGUF/resolve/main/Llama-3.2-3B-Instruct-Q5_K_M.gguf",
      "size_mb": 0,
      "is_downloaded": false,
      "is_downloading": false,
      "partial_size": 0
    }
  ]
}
```

### Error Response

```json
{
  "status": "error",
  "error": "Failed to load LLM models"
}
```

## Tauri Command: get_current_llm_model

**Purpose**: Get the currently selected LLM model ID.

### Success Response

```json
{
  "status": "ok",
  "data": "llama-3.2-3b-instruct-q5_k_m"
}
```

## Tauri Command: set_active_llm_model

**Purpose**: Persist the selected LLM model for future pipeline runs.

### Request

```json
{ "modelId": "llama-3.2-3b-instruct-q5_k_m" }
```

### Success Response

```json
{ "status": "ok", "data": null }
```

## Tauri Command: download_llm_model

**Purpose**: Start downloading an LLM model.

### Request

```json
{ "modelId": "llama-3.2-3b-instruct-q5_k_m" }
```

### Success Response

```json
{ "status": "ok", "data": null }
```

## Tauri Command: delete_llm_model

**Purpose**: Delete a downloaded LLM model.

### Request

```json
{ "modelId": "llama-3.2-3b-instruct-q5_k_m" }
```

### Success Response

```json
{ "status": "ok", "data": null }
```

## Events

- `llm-model-download-progress`: Emits download progress payloads for active LLM model downloads.
- `llm-model-download-complete`: Emits the model ID when an LLM download finishes.
- `llm-model-selection-changed`: Emits the active LLM model ID after selection changes.

## Side Effects / Logging

- Log LLM model download start/finish with model ID and file size.
- Log selection changes and fallback auto-selection decisions.
- Log auto-download of the default model when no LLM models exist.
