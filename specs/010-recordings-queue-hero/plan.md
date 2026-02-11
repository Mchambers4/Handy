# Implementation Plan: Recordings Queue Review Surface

**Branch**: `010-recordings-queue-hero` | **Date**: 2026-02-08 | **Spec**: [specs/010-recordings-queue-hero/spec.md](specs/010-recordings-queue-hero/spec.md)
**Input**: Feature specification from `/specs/010-recordings-queue-hero/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Deliver a queue-driven Recordings page in the existing History settings view that highlights a single next action via a dominant hero, groups recordings by attention state, and standardizes the detail view into transcript, Q&A, and draft narrative sections. Implementation is frontend-only UI polish in the React/Tauri app, with no backend or storage changes and no work on the Inbox view.

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: TypeScript ~5.6.3 (React 18.3), Rust 2021 (Tauri 2.9)  
**Primary Dependencies**: React, Vite, Tailwind CSS, Zustand, Tauri APIs  
**Storage**: N/A (no new storage for this UI-only change)  
**Testing**: Vitest + Testing Library; `cargo test` for backend (not expected to change)  
**Target Platform**: Windows/macOS/Linux desktop via Tauri
**Project Type**: Tauri desktop app (frontend React + backend Rust)  
**Performance Goals**: Maintain responsive UI; target 60 fps interactions on the Recordings page  
**Constraints**: Offline-capable; minimize navigation and cognitive load; English-only UI text for this change; keep existing hero copy unchanged; do not modify Inbox view  
**Scale/Scope**: Single screen UI polish; no new backend flows

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

- No enforceable constitution rules are defined (constitution file contains placeholders only).
- Result: PASS (no gates to evaluate).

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
├── App.tsx
├── App.css
├── components/
│   ├── settings/
│   │   └── history/
│   │       ├── HistorySettings.tsx
│   │       └── recordingsQueue.ts
│   ├── notes/
│   ├── shared/
│   └── ui/
├── hooks/
├── lib/
└── stores/

src-tauri/
├── src/
└── tauri.conf.json
```

**Structure Decision**: Tauri desktop app with React frontend in `src/` and Rust backend in `src-tauri/`. This feature is frontend-only and will focus on the Recordings page in `src/components/settings/history/` plus shared styling in `src/App.css`.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation                  | Why Needed         | Simpler Alternative Rejected Because |
| -------------------------- | ------------------ | ------------------------------------ |
| [e.g., 4th project]        | [current need]     | [why 3 projects insufficient]        |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient]  |

## Post-Design Constitution Check

- No enforceable constitution rules are defined (placeholders only).
- Result: PASS
