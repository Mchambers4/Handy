# Implementation Plan: Post-Processing Pipeline LLM Swap

**Branch**: `012-post-processing-pipeline` | **Date**: 2026-02-08 | **Spec**: [specs/012-post-processing-pipeline/spec.md](specs/012-post-processing-pipeline/spec.md)
**Input**: Feature specification from [specs/012-post-processing-pipeline/spec.md](specs/012-post-processing-pipeline/spec.md)

**Note**: This plan follows the `/speckit.plan` workflow.

## Summary

Swap the post-processing pipeline LLM engine from local llama-server to a remote OpenAI-compatible provider while preserving the existing Cleanup → Q&A Loop → Report flow, prompts, and UI behavior. Add an Internal provider option to keep current behavior, and route external providers through the same steps without creating new prompts.

## Technical Context

**Language/Version**: Rust (Tauri backend), TypeScript/React (frontend)  
**Primary Dependencies**: Tauri, tauri-plugin-store, React, Vite, Specta bindings  
**Storage**: Tauri store (settings persisted locally)  
**Testing**: cargo test (backend), vitest (frontend)  
**Target Platform**: Cross-platform desktop (macOS/Windows/Linux)  
**Project Type**: Desktop app with frontend + backend (Tauri)  
**Performance Goals**: Match existing post-processing latency and UI responsiveness  
**Constraints**: Preserve existing pipeline/UI; change limited to LLM engine swap  
**Scale/Scope**: Single-user desktop app

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

- Constitution file is a placeholder template with no enforceable gates. No violations detected.

## Project Structure

### Documentation (this feature)

```text
specs/012-post-processing-pipeline/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)

```text
src/
├── components/
│   └── settings/
│       └── post-processing/
├── hooks/
├── stores/
└── bindings.ts

src-tauri/
├── src/
│   ├── actions.rs
│   ├── llm_client.rs
│   ├── local_llm/
│   ├── managers/
│   ├── settings.rs
│   └── shortcut/
└── tauri.conf.json
```

**Structure Decision**: Use existing Tauri frontend/backend structure; changes span src and src-tauri.

## Phase 0: Research

- No open technical unknowns requiring external research. Decisions are documented in [specs/012-post-processing-pipeline/research.md](specs/012-post-processing-pipeline/research.md).

## Phase 1: Design & Contracts

- Data model captured in [specs/012-post-processing-pipeline/data-model.md](specs/012-post-processing-pipeline/data-model.md).
- API contracts documented in [specs/012-post-processing-pipeline/contracts/openapi.yaml](specs/012-post-processing-pipeline/contracts/openapi.yaml).
- Quickstart instructions captured in [specs/012-post-processing-pipeline/quickstart.md](specs/012-post-processing-pipeline/quickstart.md).

## Phase 1: Agent Context Update

- Run `.specify/scripts/powershell/update-agent-context.ps1 -AgentType copilot` to update agent context.

## Constitution Check (Post-Design)

- No constitution gates defined; still no violations.

## Phase 2: Planning Complete

- Stop after Phase 2 planning as required by workflow.
