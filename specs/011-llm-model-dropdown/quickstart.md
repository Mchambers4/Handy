# Quickstart: LLM Model Dropdown

## Prerequisites

- App built and runnable in dev mode.
- Debug mode toggle available (Ctrl+Shift+D on Windows/Linux, Cmd+Shift+D on macOS).

## Manual Test Steps

1. Launch the app and toggle debug mode.
2. Open the footer and verify the LLM dropdown appears alongside the voice model dropdown.
3. Open the LLM dropdown and confirm both GGUF model options are listed.
4. Download "Llama-3.2-3B-Instruct-Q5_K_M.gguf" and verify progress is shown.
5. After download completes, select the model and confirm the pipeline uses it on the next LLM run.
6. Download the second model and switch selection; confirm the pipeline uses the new model.
7. Delete the non-active model; confirm it disappears from the list.
8. Delete the active model and confirm the first available downloaded model is auto-selected.
9. Remove all downloaded LLM models, trigger the pipeline, and confirm the default model auto-downloads and the pipeline runs after completion.
10. Restart the app and confirm the selected LLM model persists.
