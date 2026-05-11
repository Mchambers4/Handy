# Implementation Plan: Embedded Local LLM Hello World

**Branch**: `007-embedded-llama-hello` | **Date**: 2026-02-07 | **Spec**: [specs/007-embedded-llama-hello/spec.md](specs/007-embedded-llama-hello/spec.md)
**Input**: Feature specification from `/specs/007-embedded-llama-hello/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Add an embedded llama.cpp hello-world path in the Tauri backend, expose it via a single dev-only action in Debug Settings, and surface output plus basic telemetry in the UI/log. A small Rust wrapper module will encapsulate llama.cpp calls and load a local GGUF model from settings, with deterministic defaults and clear error handling.

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: Rust (stable via Cargo), TypeScript/React (Vite)  
**Primary Dependencies**: Tauri, tauri-plugin-log, tokio, React, llama.cpp (new, vendored), cmake crate (build integration)  
**Storage**: Tauri settings store (JSON) and local filesystem for GGUF model  
**Testing**: cargo test, bun run vitest run (as available)  
**Target Platform**: Windows desktop (Tauri), with cross-platform compatibility retained  
**Project Type**: Desktop app (Rust backend + React frontend)  
**Performance Goals**: Hello-world completion displayed within 10 seconds on a Windows dev machine  
**Constraints**: Offline/local inference only, dev-only UI action, deterministic defaults, no crashes on invalid model path  
**Scale/Scope**: Single feature, minimal wrapper module, no pipeline integration

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

The constitution file is a placeholder template with no enforceable principles or gates. No violations detected.

## Project Structure

### Documentation (this feature)

```text
specs/[###-feature]/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)

<!--
  ACTION REQUIRED: Replace the placeholder tree below with the concrete layout
  for this feature. Delete unused options and expand the chosen structure with
  real paths (e.g., apps/admin, packages/something). The delivered plan must
  not include Option labels.
-->

```text
src/
├── components/
│   └── settings/
│       └── debug/
├── hooks/
├── bindings.ts
└── stores/

src-tauri/
├── src/
│   ├── local_llm/
│   ├── commands/
│   ├── settings.rs
│   └── lib.rs
└── build.rs

third_party/
└── llama.cpp/
```

**Structure Decision**: Existing Tauri + React repo; add a new Rust module under src-tauri and a debug UI button under existing Debug Settings. Vendor llama.cpp under third_party/.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation                  | Why Needed         | Simpler Alternative Rejected Because |
| -------------------------- | ------------------ | ------------------------------------ |
| [e.g., 4th project]        | [current need]     | [why 3 projects insufficient]        |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient]  |

## Phase 0: Research

- Review llama.cpp Windows linking approaches and select a minimal, repeatable build path.
- Confirm the existing Debug Settings screen for the dev-only button placement.

**Output**: [specs/007-embedded-llama-hello/research.md](specs/007-embedded-llama-hello/research.md)

## Phase 1: Design & Contracts

- Define the Local LLM hello-world data model (settings + run result + log entry).
- Draft the Tauri command contract for `run_local_llm_hello`.
- Write quickstart documentation for model placement, configuration, action usage, and rebuild steps.
- Update agent context via the specified script.

**Outputs**:

- [specs/007-embedded-llama-hello/data-model.md](specs/007-embedded-llama-hello/data-model.md)
- [specs/007-embedded-llama-hello/contracts/local-llm-hello.md](specs/007-embedded-llama-hello/contracts/local-llm-hello.md)
- [specs/007-embedded-llama-hello/quickstart.md](specs/007-embedded-llama-hello/quickstart.md)

## Constitution Check (Post-Design)

Re-checked: constitution file still contains placeholders and no enforceable gates. No violations.

## Phase 2: Implementation Plan

1. Vendor llama.cpp at a pinned commit under third_party/llama.cpp and add build scripts to compile the static library with MSVC /MD.
2. Add a Rust wrapper module (src-tauri/src/local_llm/) with `LocalLlmRunner`, error types, and a `run_local_llm_hello` function.
3. Extend settings to store the model path and default hello-world settings; expose a Tauri command for the run action.
4. Add a Debug Settings button and output display/log surface in the frontend.
5. Add a minimal unit test for path validation if feasible.
6. Document build and usage steps in docs/local-llm-hello-world.md and quickstart.
