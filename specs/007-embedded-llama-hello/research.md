# Research

## Decision 1: Build llama.cpp from source via CMake in build.rs (static lib, CPU-only)

- **Decision**: Use a Rust `build.rs` script with the `cmake` crate to build a static llama.cpp library from a vendored source checkout, aligned to MSVC /MD runtime on Windows.
- **Rationale**: Provides a repeatable, cross-platform build and avoids fragile prebuilt binaries while keeping the integration simple for a hello-world feature.
- **Alternatives considered**:
  - Prebuilt DLL/lib binaries: faster to adopt but risk ABI/runtime mismatches and harder to reproduce.
  - llama-server sidecar: explicitly ruled out by requirements.
  - Dynamic library linkage: adds runtime distribution complexity without functional benefit for the first proof.

## Decision 2: Dev-only button in Debug Settings

- **Decision**: Place the "Local LLM Hello World" action as a button inside the existing Debug Settings screen.
- **Rationale**: The debug screen already exists and is the closest developer-facing UI surface, minimizing new navigation or feature exposure.
- **Alternatives considered**:
  - Tray or menu item: less discoverable and adds menu wiring.
  - CLI-only action: harder to verify results visually.

## Decision 3: Use a dedicated settings entry for the hello-world model path

- **Decision**: Add a new settings field (e.g., `local_llm_hello_model_path`) for the hello-world model path, separate from typeahead settings.
- **Rationale**: Avoids coupling the hello-world proof to the typeahead pipeline and allows independent configuration and error messaging.
- **Alternatives considered**:
  - Reuse existing local typeahead model settings: faster but risks unintended interference with existing features.
