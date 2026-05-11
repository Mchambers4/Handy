# Implementation Plan: AI Prompt Settings

**Branch**: `009-ai-prompt-settings` | **Date**: 2026-02-08 | **Spec**: [specs/009-ai-prompt-settings/spec.md](specs/009-ai-prompt-settings/spec.md)
**Input**: Feature specification from /specs/009-ai-prompt-settings/spec.md

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Add two global prompt settings in the debug UI (Q and A prompt + report generation prompt), persist them in the Tauri settings store, and ensure the local LLM QA pipelines use the saved prompts for question selection and report generation.

## Technical Context

**Language/Version**: Rust (edition 2021), TypeScript 5.6, React 18, Tauri 2.9.x  
**Primary Dependencies**: tauri, tauri-plugin-store, serde, zustand, react, vite  
**Storage**: Tauri store (settings_store.json) for app settings; SQLite for history (unaffected)  
**Testing**: cargo test (Rust), vitest (TypeScript)  
**Target Platform**: Tauri desktop app (Windows/macOS/Linux)
**Project Type**: desktop app (Rust backend + React frontend)  
**Performance Goals**: N/A (settings update + prompt substitution is lightweight)  
**Constraints**: offline-capable; prompts stored locally; max prompt length 8,000 chars  
**Scale/Scope**: single-user local settings

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

- No enforceable constitution rules found (constitution is a template). Gate passes by default.
- Post-design re-check: no enforceable rules found; gate remains passed.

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
├── hooks/
└── stores/

src-tauri/
├── src/
│   ├── commands/
│   ├── local_llm/
│   └── settings.rs
└── Cargo.toml
```

**Structure Decision**: Tauri desktop app with a Rust backend in src-tauri/ and a React frontend in src/.

## Complexity Tracking

None.
