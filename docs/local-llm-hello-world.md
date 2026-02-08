# Local LLM Hello World

This page documents the embedded llama.cpp hello-world action used to verify local inference in the Handy fork.

## Prerequisites

- A local GGUF model file on disk.
- Windows dev environment with Rust and Bun installed.

## Configure the Model Path

1. Open Handy settings.
2. Navigate to Debug Settings.
3. Set "Model Path" under "Local LLM Hello World" to your GGUF file location.

## Run the Hello-World Action

1. In Debug Settings, click "Run Local LLM Hello World".
2. The generated text appears under "Hello World Output".
3. The status line shows tokens generated and elapsed time.

## Rebuild llama.cpp

- llama.cpp is built during the normal Tauri build.
- If you update the llama.cpp submodule, rebuild with:
  - `bun run tauri dev`

## Troubleshooting

- **Model path missing**: Ensure the path exists and points to a local GGUF file.
- **No output**: Check the logs for a "Local LLM hello" entry and verify the model loads successfully.
