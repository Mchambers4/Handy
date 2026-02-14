# Implementation Plan: First-Run Model Provisioning Gate

**Branch**: `019-model-provisioning-gate` | **Date**: 2026-02-13 | **Spec**: `specs/019-model-provisioning-gate/spec.md`
**Input**: Feature specification from `/specs/019-model-provisioning-gate/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Add a startup provisioning gate that verifies and repairs required local model readiness for STT, local LLM, and TTS before the main app becomes usable. The design extends existing manager/command/event patterns with an orchestration layer that coordinates per-category readiness checks, download/install/verify lifecycle, and frontend boot-state gating while preserving debug-only dropdown behavior.

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: Rust (Tauri 2 backend, edition 2021), TypeScript + React (Vite frontend)  
**Primary Dependencies**: Tauri 2, tauri-specta, reqwest, tokio, futures-util, tauri-plugin-store, existing `ModelManager`/`LlmModelManager`/`TtsManager`  
**Storage**: App data filesystem (`models`, `llm_models`, `tts_models`) + persisted settings/store metadata  
**Testing**: `cargo test` for Rust managers/commands, `bun run test` (Vitest) for frontend boot gating and selector visibility  
**Target Platform**: Cross-platform desktop (Windows/macOS/Linux via Tauri)
**Project Type**: Single desktop app (Rust backend + React frontend)  
**Performance Goals**: Ready-path startup bypasses provisioning for already-valid installs; provisioning emits responsive progress updates; no UI deadlock during failure/retry paths  
**Constraints**: Blocking gate until all required categories are ready; atomic install semantics; allowlisted model hosts; debug dropdowns remain debug-only; no forced upgrades for valid older versions  
**Scale/Scope**: 3 required model categories, startup-time orchestration, one new provisioning UX flow, command/event additions localized to model boot lifecycle

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

` .specify/memory/constitution.md ` currently contains placeholder template text and no enforceable project principles.

Pre-Phase-0 gate result: **PASS (no explicit constitutional constraints to violate)**

Operational gates applied from repository standards and spec constraints:
- Preserve manager/command/event architecture and avoid cross-cutting rewrites.
- Keep production UX minimal: no model-selection UI exposed outside debug mode.
- Keep changes i18n-compliant for new user-facing strings.
- Maintain deterministic startup behavior and non-crashing recovery for missing models.

## Project Structure

### Documentation (this feature)

```text
specs/019-model-provisioning-gate/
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
├── App.tsx
├── components/
│   ├── footer/
│   ├── llm-model-selector/
│   ├── model-selector/
│   ├── tts-model-selector/
│   └── onboarding/
├── hooks/
├── i18n/
└── stores/

src-tauri/
├── src/
│   ├── commands/
│   │   ├── models.rs
│   │   ├── llm_models.rs
│   │   └── tts.rs
│   ├── managers/
│   │   ├── model.rs
│   │   ├── llm_models.rs
│   │   └── tts.rs
│   ├── settings.rs
│   └── lib.rs
└── resources/

specs/019-model-provisioning-gate/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── contracts/
  └── model-boot-provisioning.openapi.yaml
```

**Structure Decision**: Keep the existing monorepo desktop structure and implement provisioning as incremental extensions to existing manager/command/event surfaces plus a frontend boot gate in `src/App.tsx` and provisioning UI component(s). No new top-level projects are introduced.

## Phase 0 Research Summary

- Consolidated technical decisions and alternatives in `research.md` for startup orchestration, readiness criteria, atomic install, event model, and debug-mode behavior.
- Resolved all technical context uncertainties without introducing `NEEDS CLARIFICATION` markers.

## Phase 1 Design Outputs

- Data model definitions and transitions captured in `data-model.md`.
- API/event contract surface captured in `contracts/model-boot-provisioning.openapi.yaml`.
- End-to-end developer validation flow captured in `quickstart.md`.
- Agent context refreshed via `.specify/scripts/powershell/update-agent-context.ps1 -AgentType copilot`.

## Constitution Check (Post-Design)

Post-Phase-1 gate result: **PASS**

- Design preserves existing architecture boundaries.
- Production model selectors remain hidden (debug-only preserved).
- Provisioning flow is deterministic, retryable, and failure-safe per spec.
- No unjustified complexity exemptions required.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation                  | Why Needed         | Simpler Alternative Rejected Because |
| -------------------------- | ------------------ | ------------------------------------ |
| [e.g., 4th project]        | [current need]     | [why 3 projects insufficient]        |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient]  |
