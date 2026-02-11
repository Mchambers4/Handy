# Implementation Plan: Build Flag for Internal LLM

**Branch**: `013-build-flag-disable` | **Date**: February 11, 2026 | **Spec**: [specs/013-build-flag-disable/spec.md](specs/013-build-flag-disable/spec.md)
**Input**: Feature specification from /specs/013-build-flag-disable/spec.md

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Add a Cargo feature flag that disables internal local LLM build artifacts, hides the Internal post-processing option, and ensures internal processing only runs when explicitly selected. External post-processing providers remain available and active when internal support is disabled.

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: Rust 2021 (Rust 1.93), TypeScript (Vite/React)  
**Primary Dependencies**: Tauri 2.x, tauri-plugin-store, tauri-plugin-log, Bun  
**Storage**: Tauri store (local file-backed settings)  
**Testing**: cargo test, vitest (frontend)  
**Target Platform**: macOS, Windows, Linux (desktop)  
**Project Type**: Tauri desktop app (single repo: Rust backend + React frontend)  
**Performance Goals**: N/A (feature flag + provider gating)  
**Constraints**: Must build without internal LLM artifacts when flag disabled; external providers must remain available  
**Scale/Scope**: Single application, settings + post-processing flows

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

No enforced constitution rules found (constitution file contains placeholders only). Gate: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/013-build-flag-disable/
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
├── hooks/
├── lib/
├── stores/
└── utils/

src-tauri/
├── src/
│   ├── commands/
│   ├── managers/
│   ├── local_llm/
│   └── settings.rs
├── build.rs
└── Cargo.toml
```

**Structure Decision**: Tauri desktop app with React frontend in src/ and Rust backend in src-tauri/.

## Phase 0: Research

Research completed in [specs/013-build-flag-disable/research.md](specs/013-build-flag-disable/research.md).

## Phase 1: Design

Data model and contracts defined in:

- [specs/013-build-flag-disable/data-model.md](specs/013-build-flag-disable/data-model.md)
- [specs/013-build-flag-disable/contracts/openapi.yaml](specs/013-build-flag-disable/contracts/openapi.yaml)
- [specs/013-build-flag-disable/quickstart.md](specs/013-build-flag-disable/quickstart.md)

## Constitution Check (Post-Design)

No enforced constitution rules found (constitution file contains placeholders only). Gate: PASS.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation                  | Why Needed         | Simpler Alternative Rejected Because |
| -------------------------- | ------------------ | ------------------------------------ |
| [e.g., 4th project]        | [current need]     | [why 3 projects insufficient]        |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient]  |
