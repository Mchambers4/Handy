# Implementation Plan: In-App Debug Log View

**Branch**: `022-debug-log-view` | **Date**: 2026-02-15 | **Spec**: `specs/022-debug-log-view/spec.md`
**Input**: Feature specification from `/specs/022-debug-log-view/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Add a debug-only Logs sidebar destination that serves as the app’s primary in-app diagnostic surface. The implementation introduces a live scrolling feed backed by a bounded in-memory session buffer, normalized severity (`debug|info|warn|error`), flat taxonomy tags, and deterministic multi-select filter semantics (OR within severity/tags, AND across both). Existing app diagnostics remain the event source; this feature standardizes presentation and filtering rather than adding persistence or external telemetry pipelines.

## Technical Context

**Language/Version**: Rust (edition 2021, Tauri 2 backend), TypeScript/React (Vite frontend)  
**Primary Dependencies**: Tauri command/event system, existing Rust managers, React + Zustand stores, i18next, existing Tailwind/component primitives  
**Storage**: In-memory session buffer only (no persistent log storage)  
**Testing**: `cargo test --manifest-path src-tauri/Cargo.toml` for backend behavior, `bun run test` (Vitest/RTL) for logs UI/filter behavior, `bun run lint` for i18n and frontend quality  
**Target Platform**: Cross-platform desktop (Windows/macOS/Linux) via Tauri
**Project Type**: Single desktop application (Rust backend + React frontend)  
**Performance Goals**: New log events appear in the open Logs view quickly enough for interactive debugging (<250ms typical local update latency); filter updates feel immediate (<100ms for typical in-memory sets)  
**Constraints**: Debug-mode only visibility; fixed severity enum; flat tag list; bounded in-memory buffer with oldest-first eviction; no default persistence across restart  
**Scale/Scope**: One new debug sidebar route/view, one backend/frontend diagnostics stream contract, one shared taxonomy definition, and filter state handling for internal developer/QA workflows

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

`.specify/memory/constitution.md` currently contains template placeholders and does not define enforceable project-specific constitutional rules.

Pre-Phase-0 gate result: **PASS (no explicit constitutional constraints to violate)**

Operational gates applied from repository standards and approved spec:

- Preserve existing Tauri manager-command-event architecture (no separate logging service/process).
- Keep all new user-facing UI strings translation-backed via i18next.
- Enforce debug-mode gating so log tooling is unavailable in non-debug user mode.
- Maintain session-only diagnostics scope (no local persistence by default).
- Keep filtering semantics deterministic and consistent with clarified OR/AND behavior.

## Project Structure

### Documentation (this feature)

```text
specs/022-debug-log-view/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── debug-logs.openapi.yaml
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── App.tsx
├── components/
│   ├── Sidebar.tsx
│   └── settings/
│       └── debug/
│           └── LogsView.tsx
├── hooks/
│   └── useDebugLogs.ts
├── stores/
│   └── debugLogStore.ts
└── i18n/
    └── locales/
        └── en/translation.json

src-tauri/
└── src/
    ├── commands/
    │   └── debug_logs.rs
    ├── managers/
    │   └── debug_logs.rs
    └── lib.rs
```

**Structure Decision**: Keep the existing single-app Tauri architecture and add debug-log capabilities as incremental backend manager/command additions plus a new debug settings view and sidebar entry in the existing frontend structure.

## Phase 0 Research Summary

- Resolved bounded session-buffer strategy and eviction policy (newest retained, oldest evicted).
- Selected normalized severity model and flat tag taxonomy governance approach.
- Defined deterministic filter semantics for multi-select behavior.
- Confirmed diagnostic visibility remains in-app only and debug-gated, with no default persistence.

## Phase 1 Design Outputs

- Defined entities, validations, and state behaviors in `data-model.md`.
- Defined logs query/stream contract in `contracts/debug-logs.openapi.yaml`.
- Captured setup and validation steps in `quickstart.md`.
- Updated agent context via `.specify/scripts/powershell/update-agent-context.ps1 -AgentType copilot`.

## Constitution Check (Post-Design)

Post-Phase-1 gate result: **PASS**

- Design remains within existing manager-command-event architecture.
- Design preserves i18n and debug-mode visibility boundaries.
- Design enforces fixed severity enum, flat taxonomy, and deterministic filter logic.
- Design preserves session-only scope with bounded in-memory retention.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed                                                   | Simpler Alternative Rejected Because |
| --------- | ------------------------------------------------------------ | ------------------------------------ |
| None      | No constitutional violations requiring complexity exemptions | N/A                                  |
