# Implementation Plan: Local Notes with Ghost Typeahead

**Branch**: `003-local-notes-ghost-typeahead` | **Date**: February 6, 2026 | **Spec**: [specs/003-local-notes-ghost-typeahead/spec.md](specs/003-local-notes-ghost-typeahead/spec.md)
**Input**: Feature specification from `/specs/003-local-notes-ghost-typeahead/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Deliver a local-first notes experience with a plain-text editor and inline ghost text suggestions. Notes persist to SQLite via a new Rust manager and Tauri commands, while the editor uses CodeMirror 6 with inline decorations for mocked suggestions. Autosave runs on a 400 ms debounce with a transient saving indicator, and the suggestion provider is deterministic using a small dictionary keyed by last-word prefix.

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: TypeScript 5.6, React 18.3, Rust 2021  
**Primary Dependencies**: Tauri 2.9, Tailwind CSS 4, Zustand, rusqlite + rusqlite_migration, CodeMirror 6 (add)  
**Storage**: SQLite in app data directory (rusqlite)  
**Testing**: cargo test (Rust), Vitest + React Testing Library (add)  
**Target Platform**: Tauri desktop app (Windows/macOS/Linux)  
**Project Type**: Desktop app with React frontend + Rust backend  
**Performance Goals**: Smooth typing with no perceived lag; autosave completion within 1s; suggestion display within 100 ms after debounce  
**Constraints**: Offline-only, plain text only, no network calls, inline ghost text (no dropdown)  
**Scale/Scope**: Single-user local notes; hundreds to thousands of notes

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

- No enforceable constitution rules found in [constitution](.specify/memory/constitution.md). Gate passes by default.
- Post-Phase 1 check: No changes required; still passes.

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
├── components/
│   ├── notes/
│   └── ui/
├── hooks/
├── stores/
├── lib/
└── App.tsx

src-tauri/
├── src/
│   ├── commands/
│   ├── managers/
│   ├── lib.rs
│   └── main.rs
```

**Structure Decision**: Use the existing Tauri split (React frontend in src, Rust backend in src-tauri). Notes UI lives under src/components/notes, state in stores/hooks, and the SQLite-backed NotesManager plus commands in src-tauri/src/managers and src-tauri/src/commands.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation                  | Why Needed         | Simpler Alternative Rejected Because |
| -------------------------- | ------------------ | ------------------------------------ |
| [e.g., 4th project]        | [current need]     | [why 3 projects insufficient]        |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient]  |
