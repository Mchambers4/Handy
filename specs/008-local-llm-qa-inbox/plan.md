# Implementation Plan: Local LLM Q&A Inbox Smoke Test (Threaded)

**Branch**: `008-local-llm-qa-inbox` | **Date**: 2026-02-07 | **Spec**: [specs/008-local-llm-qa-inbox/spec.md](specs/008-local-llm-qa-inbox/spec.md)
**Input**: Feature specification from /specs/008-local-llm-qa-inbox/spec.md

**Note**: This template is filled in by the /speckit.plan command. See .specify/templates/commands/plan.md for the execution workflow.

## Summary

Add a minimal, threaded Q&A smoke test that hooks into transcript persistence, runs local llama.cpp question/final prompts, stores thread state alongside transcripts, and exposes an Inbox UI to record one answer and produce a draft narrative.

## Technical Context

**Language/Version**: Rust (edition 2021), TypeScript 5.6, React 18, Tauri 2.9.x  
**Primary Dependencies**: tauri, tauri-plugin-log, rusqlite + rusqlite_migration, uuid, react, zustand, vite  
**Storage**: SQLite in app data dir (history.db for transcripts, notes.db for notes); threads will live in history.db  
**Testing**: cargo test (Rust), vitest (TypeScript)  
**Target Platform**: Tauri desktop app (Windows/macOS/Linux)  
**Project Type**: desktop app (Rust backend + React frontend)  
**Performance Goals**: keep question prompt + final prompt under 2 minutes for the smoke test  
**Constraints**: offline local inference only; no TTS; no cloud sync; reuse existing recording/transcription pipeline  
**Scale/Scope**: single-user local workflow; single deterministic Q&A turn for smoke test

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

- No enforceable constitution rules found (constitution is a template). Gate passes by default.
- Post-design re-check: no enforceable rules found; gate remains passed.

## Project Structure

### Documentation (this feature)

```text
specs/008-local-llm-qa-inbox/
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
│   ├── notes/
│   └── settings/
├── hooks/
├── lib/
└── stores/

src-tauri/
├── src/
│   ├── actions.rs
│   ├── commands/
│   ├── local_llm/
│   └── managers/
└── Cargo.toml
```

**Structure Decision**: Tauri desktop app with a Rust backend in src-tauri/ and a React frontend in src/.

## Complexity Tracking

None.
