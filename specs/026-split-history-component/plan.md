# Implementation Plan: History screen refactor: split large component safely (pass 1)

**Branch**: `026-split-history-component` | **Date**: 2026-03-01 | **Spec**: `specs/026-split-history-component/spec.md`
**Input**: Feature specification from `/specs/026-split-history-component/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Refactor the History screen UI into smaller presentational modules without changing runtime behavior, external contracts, accessibility semantics, event/poll wiring, or queue behavior. This pass extracts the hero section and queue-group rendering as required, keeps `HistoryEntryComponent` API/ref compatibility exact, and verifies parity through targeted smoke flows and existing type/lint/test checks.

## Technical Context

**Language/Version**: TypeScript 5.6 + React 18 frontend, Rust 2021 backend (unchanged in this pass)  
**Primary Dependencies**: React, react-i18next, Zustand, Tauri API/event bridge, existing UI components (`Button`, `AudioPlayer`)  
**Storage**: N/A (no schema/data-model persistence changes in pass 1)  
**Testing**: Vitest + Testing Library (targeted history tests), `bunx tsc --noEmit`, `bun run lint`, optional `cargo check` for integration safety  
**Target Platform**: Cross-platform desktop app via Tauri (Windows/macOS/Linux)
**Project Type**: Single desktop application (Rust backend + React frontend)  
**Performance Goals**: No user-visible latency regressions; preserve existing polling cadence (500ms) and event response behavior  
**Constraints**: No behavioral drift; no command/event contract changes; no new dependencies; preserve accessibility and keyboard/focus behavior  
**Scale/Scope**: Refactor of `HistorySettings`/`HistoryEntryComponent` presentation boundaries with exact API compatibility and minimum extraction of hero + queue-group rendering

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

`.specify/memory/constitution.md` currently contains placeholder template content with no enforceable project-specific principles.

Pre-Phase-0 gate result: **PASS (no explicit constitutional constraints to violate)**

Operational gates applied for this feature:

- Keep runtime behavior and side-effect ordering unchanged.
- Keep Tauri command/event names, payloads, and polling interval unchanged.
- Preserve exact `HistoryEntryComponent` exported component/ref contract compatibility.
- Preserve accessibility semantics and keyboard/focus behavior.
- Restrict this pass to presentational extraction and prop plumbing (no controller-logic migration).

## Project Structure

### Documentation (this feature)

```text
specs/026-split-history-component/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── history-screen-refactor.openapi.yaml
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── components/
│   └── settings/
│       └── history/
├── hooks/
├── stores/
├── i18n/
└── test/

src-tauri/
└── src/
    ├── commands/
    ├── managers/
    └── lib.rs
```

**Structure Decision**: Keep the existing single Tauri app structure. Implement pass-1 extraction inside `src/components/settings/history/` by moving hero and queue-group rendering into dedicated presentational modules while retaining all existing orchestration/effects in `HistorySettings` and preserving `HistoryEntryComponent` API compatibility.

## Phase 0 Research Summary

- Use presentational-first extraction: move JSX-heavy sections first, keep controller/effects in place.
- Introduce one queue-group reusable renderer to remove repeated section mapping blocks without changing order/labels.
- Preserve command/event/polling behavior by keeping all side-effect hooks in `HistorySettings` unchanged.
- Keep exact `HistoryEntryComponent` exports/signatures to prevent downstream breakage.
- Validate parity via user-visible smoke scenarios rather than internal trace equivalence.

## Phase 1 Design Outputs

- Defined refactor entities, invariants, and state expectations in `data-model.md`.
- Defined integration stability contract for unchanged history-related operations/events in `contracts/history-screen-refactor.openapi.yaml`.
- Captured local validation steps and parity checks in `quickstart.md`.
- Updated agent context via `.specify/scripts/powershell/update-agent-context.ps1 -AgentType copilot`.

## Constitution Check (Post-Design)

Post-Phase-1 gate result: **PASS**

- Design keeps behavior/contract invariants explicitly unchanged.
- Design respects extraction-only scope for pass 1.
- No enforceable constitution principles are currently defined in repository constitution file.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed                                        | Simpler Alternative Rejected Because |
| --------- | ------------------------------------------------- | ------------------------------------ |
| None      | No constitutional violations requiring exemptions | N/A                                  |

## Implementation Completion Notes (2026-03-01)

- Completed pass-1 extraction goals with behavior-preserving boundaries:
  - Hero section extraction (`HistoryHeroSection.tsx`)
  - Queue-group section extraction (`HistoryQueueGroupSection.tsx`)
  - Entry follow-up/report panel extraction (`HistoryEntryFollowUpPanel.tsx`, `HistoryEntryReportPanel.tsx`)
  - Entry component extraction into dedicated module (`HistoryEntryComponent.tsx`) while preserving exported API compatibility from `HistorySettings.tsx`
- Preserved contract invariants:
  - No Tauri command/event name or payload changes
  - Polling cadence preserved at 500ms
  - Keyboard/focus/ARIA semantics preserved in extracted UI paths
- Validation evidence captured:
  - `HistorySettings.tsx` reduced from 2826 to 1148 lines (~59.4%)
  - `bun run vitest --run src/test/history/reviewUpdateDraftVersioning.test.tsx` PASS
  - `bun run lint` PASS
- Remaining work is manual sign-off execution/documentation in quickstart checklist items (US1 smoke, a11y smoke, final end-to-end sign-off).
