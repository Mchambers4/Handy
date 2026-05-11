# Implementation Plan: Notes Sync to Mock Server

**Branch**: `006-sync-notes-mock` | **Date**: 2026-02-07 | **Spec**: [specs/006-sync-notes-mock/spec.md](specs/006-sync-notes-mock/spec.md)
**Input**: Feature specification from `/specs/006-sync-notes-mock/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Add mock sync for notes using the existing history sync enablement, mock toggle, and schedule. Persist note sync status fields in the notes database, reuse the same startup + periodic sync cadence, and expose per-note sync status and retry in the notes list UI.

## Technical Context

**Language/Version**: Rust 2021 (backend), TypeScript 5.6 + React 18 (frontend)  
**Primary Dependencies**: Tauri 2.9, tokio, reqwest, rusqlite, serde; frontend React, Zustand, i18next  
**Storage**: SQLite via rusqlite (notes.db, history.db)  
**Testing**: cargo test (Rust), vitest (frontend)  
**Target Platform**: Desktop (Windows/macOS/Linux)  
**Project Type**: Tauri desktop app (Rust backend + React frontend)  
**Performance Goals**: Notes sync status updates in UI within 2 seconds; periodic sync every 5 minutes  
**Constraints**: Offline-capable; must not block UI; mock server optional  
**Scale/Scope**: Single-user desktop app, hundreds to thousands of notes

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

- ERROR: .specify/memory/constitution.md contains placeholders and no enforceable rules. Constitution must be clarified to evaluate gates.

## Project Structure

### Documentation (this feature)

```text
specs/006-sync-notes-mock/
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
│   └── notes/
├── hooks/
├── stores/
└── lib/

src-tauri/
├── src/
│   ├── managers/
│   ├── commands/
│   └── settings.rs
```

**Structure Decision**: Use the existing Tauri split with Rust backend in src-tauri/src and React frontend in src.

## Phase 0: Outline & Research

### Research Tasks

- Review history sync cadence, settings, and mock behavior to mirror for notes sync.
- Identify where to hook notes sync into existing periodic scheduler.

### Research Findings

Documented in research.md.

## Phase 1: Design & Contracts

### Data Model

- Add note sync fields to the notes database and note DTOs.
- Define sync status states and lifecycle mapping to UI indicators.

### Contracts

- Define mock server request contract for note sync payloads.

### UX/Behavior

- Surface status in the notes list only, with optional manual retry for failed notes.
- Sync triggers at app start and on the same 5-minute interval as history sync.

## Phase 2: Implementation Planning

### Backend

- Extend notes schema with sync_status, sync_attempts, last_sync_at, last_sync_error.
- Add NotesManager sync methods: list pending/failed notes, sync_note (mock/real), update sync status, emit notes-sync-updated event.
- Reuse settings: sync_enabled, sync_endpoint, use_mocked_sync.
- Trigger notes sync on startup and periodic interval alongside history sync.
- Add command for manual retry (note id or all pending/failed notes).

### Frontend

- Extend Note type to include sync metadata.
- Update notes store to handle sync status updates and manual retry action.
- Display status indicator in NotesList rows and include retry control for failed notes.
- Listen for notes sync update events and refresh the list without full reload.

### Testing

- Rust unit tests for notes migrations and sync status updates.
- Verify sync scheduler triggers when sync is enabled and respects mock mode.
- Frontend tests for status indicator rendering and retry action.

## Constitution Check (Post-Design)

- ERROR: Constitution file remains placeholder; no enforceable rules to validate.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation              | Why Needed                        | Simpler Alternative Rejected Because         |
| ---------------------- | --------------------------------- | -------------------------------------------- |
| Constitution undefined | Plan required for current feature | No alternative without constitution guidance |
