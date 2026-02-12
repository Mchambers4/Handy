# Implementation Plan: Quick Hotkey Q&A Entry

**Branch**: `016-quick-hotkey-qa` | **Date**: 2026-02-12 | **Spec**: [specs/016-quick-hotkey-qa/spec.md](specs/016-quick-hotkey-qa/spec.md)
**Input**: Feature specification from `/specs/016-quick-hotkey-qa/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Preserve push-to-talk recording as the primary hotkey behavior while adding a quick-tap gesture (<=250ms) that enters Q&A interview mode for the first needs-attention recording. Implement deterministic gesture classification in backend shortcut handling, preserve no-op protections for no-target and active-recording cases, and coordinate backend window focus with frontend history/interview state activation.

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: Rust (stable) backend, TypeScript/React frontend  
**Primary Dependencies**: Tauri, tauri-plugin-global-shortcut, handy-keys, Zustand, i18next  
**Storage**: Existing settings store and history/QA persistence (SQLite via managers)  
**Testing**: `cargo test`/`cargo check` for Rust; `vitest`/`bun run build` for frontend validation  
**Target Platform**: Desktop (Windows/macOS/Linux)
**Project Type**: Single desktop app (Tauri + React)  
**Performance Goals**: Gesture classification and action routing should not add perceptible hotkey latency; maintain existing recording start/stop responsiveness  
**Constraints**: Push-to-talk behavior is non-negotiable, quick tap threshold fixed at 250ms, quick tap must no-op when no target or active recording  
**Scale/Scope**: Single-user desktop workflow; one hotkey interaction processed at a time

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

No enforceable constitution rules found (constitution file is a placeholder template). No gates apply.

## Project Structure

### Documentation (this feature)

```text
specs/016-quick-hotkey-qa/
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
│       └── history/
├── stores/
└── bindings.ts

src-tauri/
└── src/
  ├── shortcut/
  ├── commands/
  ├── managers/
  └── lib.rs

specs/
└── 016-quick-hotkey-qa/
```

**Structure Decision**: Keep current single Tauri app structure; implement backend hotkey classification in `src-tauri/src/shortcut/*` and frontend interview/selection activation in `src/components/settings/history/*` and related stores.

## Phase 0: Research

- Confirm robust press/release timing strategy that works for both `tauri` and `handy_keys` shortcut implementations.
- Define source of truth for first needs-attention selection to match existing queue semantics.
- Define backend↔frontend signaling approach for quick-tap answer-mode activation without violating no-op constraints.

## Phase 1: Design & Contracts

- Model hotkey interaction lifecycle, quick-tap decision state, and interview activation request payload.
- Specify command/event contract for quick-tap flow (focus app, target needs-attention recording, enter interview mode).
- Define manual verification flow for hold/tap separation, no-target no-op, and active-recording ignore behavior.

## Constitution Check (Post-Design)

No enforceable constitution rules found (constitution file is a placeholder template). No gates apply.

## Phase 2: Planning

- Break work into backend gesture classification, target selection orchestration, and frontend history/interview activation tasks.
- Sequence implementation to preserve push-to-talk invariants first, then add quick-tap entry path.
- Add validation tasks for mixed hold/tap behavior and edge-case no-op guarantees.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation                  | Why Needed         | Simpler Alternative Rejected Because |
| -------------------------- | ------------------ | ------------------------------------ |
| [e.g., 4th project]        | [current need]     | [why 3 projects insufficient]        |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient]  |
