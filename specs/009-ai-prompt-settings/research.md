# Research: AI Prompt Settings

## Decision 1: Persist prompts in the existing Tauri settings store

- **Decision**: Store the Q and A prompt and report prompt in `AppSettings` and persist via tauri-plugin-store (settings_store.json).
- **Rationale**: The app already loads and saves settings through `get_settings`/`write_settings`, and the frontend uses `getAppSettings`/`updateSetting` flows. This keeps the feature consistent with existing settings persistence.
- **Alternatives considered**: A separate JSON file on disk; storing in SQLite alongside QA history.

## Decision 2: Use prompt templates with placeholders and ship defaults matching current behavior

- **Decision**: Store prompt text as user-editable templates that include placeholders (e.g., `{{transcript}}`, `{{qa_block}}`, `{{turn_index}}`) and initialize defaults to the current hard-coded prompts in the QA pipeline.
- **Rationale**: Maintains current QA behavior while enabling edits. Placeholders preserve access to dynamic content without adding new APIs.
- **Alternatives considered**: Append fixed transcript/Q&A sections after the user prompt; keep prompts hard-coded and only allow a prefix.

## Decision 3: Surface prompt editing in the Debug settings group

- **Decision**: Add the two prompt fields to the existing Debug settings UI, wired to the settings store and existing update flows.
- **Rationale**: Debug settings already host similar developer-facing options (log level, local LLM hello); this avoids new navigation and leverages existing settings infrastructure.
- **Alternatives considered**: A new standalone debug screen; CLI-only prompt management.
