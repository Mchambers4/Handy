# Implementation Plan: LLM Model Dropdown

**Branch**: `011-llm-model-dropdown` | **Date**: February 8, 2026 | **Spec**: [specs/011-llm-model-dropdown/spec.md](specs/011-llm-model-dropdown/spec.md)
**Input**: Feature specification from `/specs/011-llm-model-dropdown/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Add a debug-only LLM model dropdown in the footer that mirrors the existing voice model selector, supports download/delete/status/progress, persists selection, and forces the pipeline to use the selected GGUF model. Replace settings-based LLM model selection with the new dropdown-driven selection, including auto-download of the default model when no LLM models are present.

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: Rust (stable) backend, TypeScript/React frontend  
**Primary Dependencies**: Tauri, React, Vite, tokio, reqwest, transcribe_rs  
**Storage**: Tauri app data directory + settings store  
**Testing**: cargo test, Vitest (frontend)  
**Target Platform**: Desktop (Windows/macOS/Linux)
**Project Type**: Desktop app (Tauri + React frontend)  
**Performance Goals**: Keep UI responsive during downloads; no added latency to inference beyond model load  
**Constraints**: Offline-capable after download; large GGUF files require resilient downloads  
**Scale/Scope**: Single-user desktop app

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

No enforceable constitution rules found (constitution file is a placeholder). No gates apply.

## Project Structure

### Documentation (this feature)

```text
specs/011-llm-model-dropdown/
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
│   ├── footer/
│   └── model-selector/
├── hooks/
├── lib/
└── stores/

src-tauri/
├── src/
│   ├── commands/
│   ├── managers/
│   ├── settings.rs
│   └── actions.rs
└── resources/

specs/
└── 011-llm-model-dropdown/
```

**Structure Decision**: Single Tauri desktop app with React frontend and Rust backend.

## Phase 0: Research

- Confirm how current voice model downloads are hosted and stored.
- Identify existing settings keys and pipelines that select LLM models.
- Validate expected event patterns for model download progress and completion.

## Phase 1: Design & Contracts

- Design LLM model catalog, selection persistence, and download status tracking.
- Define Tauri command/event contracts for listing, downloading, deleting, and selecting LLM models.
- Define how pipeline auto-selects a fallback model and auto-downloads the default when none exist.

## Constitution Check (Post-Design)

No enforceable constitution rules found (constitution file is a placeholder). No gates apply.

## Phase 2: Planning

- Break implementation into frontend UI, backend model management, and pipeline integration tasks.
- Identify required migrations (settings removal and selected model persistence).
