# Implementation Plan: Transcript History Sync Status

**Branch**: `002-history-sync-status` | **Date**: 2026-02-06 | **Spec**: [specs/002-history-sync-status/spec.md](specs/002-history-sync-status/spec.md)
**Input**: Feature specification from [specs/002-history-sync-status/spec.md](specs/002-history-sync-status/spec.md)

## Summary

Add per-entry sync status to History by extending the SQLite schema and History entry model, render status dots in the History UI, and implement a Rust-side sync engine that updates rows and emits events. Support a settings-driven switch between mocked sync and a real HTTP endpoint without UI changes.

## Technical Context

**Language/Version**: Rust (stable), TypeScript 5.6, React 18, Tauri 2  
**Primary Dependencies**: tauri, rusqlite, rusqlite_migration, tauri-plugin-store, tauri-specta, Vite  
**Storage**: SQLite (history.db) and recordings on disk  
**Testing**: cargo test; manual UI validation (no frontend test runner configured)  
**Target Platform**: Windows/macOS/Linux desktop  
**Project Type**: Desktop app (Tauri + React frontend + Rust backend)  
**Performance Goals**: Status indicator visible within 1s of list render; UI updates within 2s of sync completion  
**Constraints**: Offline-capable; sequential sync; no additional local stores  
**Scale/Scope**: Single-user desktop app with local history database

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

No enforceable constitution rules found in .specify/memory/constitution.md (template only). Gate passes by default.

Post-design check: unchanged; still no enforceable rules.

## Project Structure

### Documentation (this feature)

```text
specs/002-history-sync-status/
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
├── bindings.ts
└── components/
    └── settings/
        └── history/
            └── HistorySettings.tsx

src-tauri/
└── src/
    ├── commands/
    │   └── history.rs
    ├── managers/
    │   └── history.rs
    ├── settings.rs
    └── lib.rs
```

**Structure Decision**: Keep the existing Tauri + React structure, adding sync logic in Rust managers/commands and UI updates in HistorySettings.

## Complexity Tracking

No constitution violations to track.
