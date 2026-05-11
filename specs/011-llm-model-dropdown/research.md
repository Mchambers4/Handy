# Research: LLM Model Dropdown

## Decision 1: Reuse existing model download mechanics

- **Decision**: Implement LLM model downloads using the same download/persistence approach as the existing voice model ModelManager, stored under the app data models directory with a dedicated LLM subfolder.
- **Rationale**: Keeps behavior consistent with the current model download flow, including progress reporting and partial downloads, while isolating LLM files from voice models.
- **Alternatives considered**: Reusing the exact same models folder without a subfolder (rejected to avoid filename collisions and simplify cleanup).

## Decision 2: Host LLM GGUF files alongside existing model assets

- **Decision**: Host the two GGUF models on the same blob storage domain used by existing model downloads.
- **Rationale**: The app already relies on this domain for model downloads, so adding GGUF files there keeps distribution consistent.
- **Alternatives considered**: Bundling GGUF models with the app (rejected due to size) or introducing a new CDN (rejected as unnecessary complexity).

## Decision 3: Persist LLM model selection in settings

- **Decision**: Store the selected LLM model ID in the settings store and resolve the active LLM model from that selection (with auto-selection fallback).
- **Rationale**: Aligns with existing settings-driven behavior while moving the source of truth to the new dropdown.
- **Alternatives considered**: Storing selection only in memory (rejected because the selection must persist across restarts).

## Decision 4: Mirror voice model events for LLM models

- **Decision**: Emit LLM download progress and completion events that mirror the existing voice model event patterns so the frontend can reuse the same UI logic.
- **Rationale**: Reduces new UI code and keeps the dropdown behavior consistent.
- **Alternatives considered**: Polling for download state (rejected due to unnecessary latency and complexity).
