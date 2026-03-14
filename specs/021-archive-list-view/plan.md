# Implementation Plan: Archives (No Deletion) + Archive List View

**Branch**: `021-archive-list-view` | **Date**: 2026-02-14 | **Spec**: `specs/021-archive-list-view/spec.md`
**Input**: Feature specification from `/specs/021-archive-list-view/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Replace hard delete with reversible archive semantics for transcript history, add a top-level Archive navigation section, and implement paginated archived listing with unarchive. The implementation adds `archived_at` and `updated_at` storage fields plus archive-focused indexes, replaces delete command paths with archive commands, introduces archived-list query APIs with fixed page size 50 and deterministic ordering (`archived_at DESC, updated_at DESC`), and refreshes History/Archive views via existing event invalidation patterns.

## Technical Context

**Language/Version**: Rust (edition 2021, Tauri 2 backend), TypeScript/React (Vite frontend)  
**Primary Dependencies**: Tauri command/state system, `rusqlite` + `rusqlite_migration`, Specta-generated command bindings, React + Zustand UI state, i18next translations  
**Storage**: Local SQLite database (`history.db`, table `transcription_history`) and local recording files  
**Testing**: `cargo test --manifest-path src-tauri/Cargo.toml`, existing `HistoryManager` unit tests, `bun run test` (Vitest/RTL) for UI list/interaction behavior  
**Target Platform**: Cross-platform desktop (Windows/macOS/Linux) via Tauri
**Project Type**: Single desktop application (Rust backend + React frontend)  
**Performance Goals**: Archive page fetch remains responsive for 5k archived entries (first visible page under ~2s on supported desktop environments); archive/unarchive reflected in list state within ~1s in typical local conditions  
**Constraints**: No delete affordance or delete command path for transcripts; fixed archive page size of 50; case-sensitive archived search over full transcript text; no new History include-archived toggle; no audit export functionality  
**Scale/Scope**: One migration set, one manager/command surface expansion, one new sidebar section + Archive list UI, one history behavior change (exclude archived by default), refresh behavior for both History and Archive surfaces

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

`.specify/memory/constitution.md` currently contains placeholder/template text and does not define enforceable project-specific principles.

Pre-Phase-0 gate result: **PASS (no explicit constitutional constraints to violate)**

Operational gates applied from repository standards and the approved spec:

- Preserve existing manager/command/event architecture and extend `HistoryManager`/history commands rather than introducing new storage subsystems.
- Keep all user-facing strings translation-backed via i18next keys (no hardcoded JSX labels).
- Maintain existing cloud sync behavior and avoid scope creep into audit export or cryptographic/event-stream features.
- Ensure archive/unarchive idempotency and deterministic archived pagination ordering.
- Keep UI responsive through paginated loading and loading-state feedback.

## Project Structure

### Documentation (this feature)

```text
specs/021-archive-list-view/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── archive-history.openapi.yaml
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── App.tsx
├── bindings.ts
├── components/
│   ├── Sidebar.tsx
│   └── settings/
│       └── history/
│           └── HistorySettings.tsx
├── hooks/
│   └── useTranscriptTypeaheadProvider.ts
└── i18n/
  └── locales/
    └── en/translation.json

src-tauri/
└── src/
  ├── lib.rs
  ├── commands/
  │   └── history.rs
  └── managers/
    └── history.rs
```

**Structure Decision**: Keep the existing single-app Tauri architecture and implement Archive as incremental changes in the current history manager/commands and settings UI sidebar/history components. No new top-level service or project is introduced.

## Phase 0 Research Summary

- Resolved migration and index strategy for soft archive state with safe upgrade behavior and deterministic archived paging.
- Selected command and idempotency behavior for archive/unarchive, including explicit not-found errors for missing IDs.
- Chosen MVP invalidation strategy: emit existing history update events and refresh affected list views; avoid risky optimistic cache mutations.
- Captured search behavior implications for case-sensitive full-text matching and practical SQLite query patterns.

## Phase 1 Design Outputs

- Defined entities, validations, and state transitions in `data-model.md`.
- Defined command-style archive/history contract in `contracts/archive-history.openapi.yaml`.
- Captured implementation/validation workflow in `quickstart.md`.
- Updated agent context via `.specify/scripts/powershell/update-agent-context.ps1 -AgentType copilot`.

## Constitution Check (Post-Design)

Post-Phase-1 gate result: **PASS**

- Design remains within existing manager-command-event architecture.
- Design enforces no-delete behavior while preserving storage and sync boundaries.
- Archive list pagination/search constraints and deterministic sorting are explicit in contracts/data model.
- No constitutional exemptions are required.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed                                                   | Simpler Alternative Rejected Because |
| --------- | ------------------------------------------------------------ | ------------------------------------ |
| None      | No constitutional violations requiring complexity exemptions | N/A                                  |
