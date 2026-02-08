# Quickstart: Embedded Local LLM Hello World

## Prerequisites

- A local GGUF model file on disk.
- Windows dev environment with Rust and Bun installed.

## Configure Model Path

1. Open the app settings.
2. Navigate to Debug Settings.
3. Set the Local LLM Hello World model path to the GGUF file location.

## Run the Hello-World Action

1. In Debug Settings, click "Local LLM Hello World".
2. Confirm the generated text appears in the output area or log view.

## Rebuild llama.cpp

- The llama.cpp library is built during the normal Tauri build.
- If the vendor source changes, run the normal build command again:
  - `bun run tauri dev`
