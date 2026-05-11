# Implementation Plan: Local TTS Question Playback

**Branch**: `018-piper-tts-playback` | **Date**: February 13, 2026 | **Spec**: [specs/018-piper-tts-playback/spec.md](specs/018-piper-tts-playback/spec.md)
**Input**: Feature specification from `/specs/018-piper-tts-playback/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Add offline-first Piper-based TTS playback for Q&A prompts using an explicit manager pattern in Tauri backend and existing bottom-bar model selector UX conventions. Playback is hotkey-gated, session-locked, non-blocking on errors, and uses the same model distribution/trust standard as current STT/LLM flows, with no visual workflow changes beyond status updates.

## Technical Context

**Language/Version**: Rust (stable, Tauri 2 backend), TypeScript/React (Vite frontend)  
**Primary Dependencies**: Tauri state + events, existing model managers (`model.rs`, `llm_models.rs`), existing Q&A manager (`qa.rs`), existing settings store (`settings.rs`), Piper CLI subprocess integration  
**Storage**: App data filesystem for models and temp WAV files; existing tauri-plugin-store-backed settings persistence  
**Testing**: `cargo test` (unit/integration), targeted QA manager flow tests, smoke test with Piper/mock binary gated by env flag  
**Target Platform**: Desktop Tauri app on Windows/macOS/Linux (with explicit Windows hidden-console behavior)  
**Project Type**: Single-repo desktop app (Rust backend + React frontend)  
**Performance Goals**: Cold start playback under 1.5s; warm playback start under 500ms; no UI blocking  
**Constraints**: Offline-first for installed models; hotkey-only activation; no playback for UI-click initiated sessions; audio mode immutable per session; preserve existing UI behavior  
**Scale/Scope**: One new backend manager + command/event plumbing + one footer selector path + Q&A session-mode integration for active thread question flow

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

No enforceable constitution rules exist in `.specify/memory/constitution.md` (placeholder template only). Gate status: PASS.

Supplemental repository gates applied from project guidance:

- Maintain manager/event architecture consistency with existing backend managers.
- Keep frontend strings localizable and avoid UI redesign.
- Preserve offline-first behavior and non-blocking error handling.

## Project Structure

### Documentation (this feature)

```text
specs/018-piper-tts-playback/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── components/
│   ├── footer/
│   ├── model-selector/
│   └── llm-model-selector/
├── hooks/
├── stores/
└── bindings.ts

src-tauri/
└── src/
    ├── lib.rs
    ├── settings.rs
    ├── actions.rs
    ├── commands/
    │   ├── mod.rs
    │   ├── models.rs
    │   ├── llm_models.rs
    │   └── qa.rs
    ├── managers/
    │   ├── mod.rs
    │   ├── model.rs
    │   ├── llm_models.rs
    │   ├── qa.rs
    │   └── tts.rs
    └── shortcut/
        └── handler.rs
```

**Structure Decision**: Keep the existing single-repo structure and add TTS as a first-class manager plus selector path that mirrors STT/LLM patterns. Integrate Q&A trigger points in existing action/command flow rather than creating a new subsystem.

## Phase 0: Research

- Confirm subprocess supervision strategy for Piper lifecycle (spawn, health checks, restart, shutdown).
- Confirm model distribution and validation policy by mirroring current STT/LLM governance standards.
- Confirm session-locked audio mode semantics and queue behavior for overlapping question events.
- Confirm temp-file and playback cleanup guarantees across success/failure paths.
- Confirm smoke-test strategy using real Piper locally and mock binary in CI via environment gating.

## Phase 1: Design & Contracts

- Define data model for TTS model metadata, playback preferences, session audio mode, and playback attempts.
- Define contracts for model listing/download/select, TTS status events, and Q&A-triggered speak lifecycle.
- Define quickstart validation path covering hotkey flow, UI-click isolation, persistence, and error tolerance.
- Map integration points for `settings.rs`, `managers/mod.rs`, new `managers/tts.rs`, `actions.rs`, and footer selector UI.

## Constitution Check (Post-Design)

No enforceable constitution rules exist in `.specify/memory/constitution.md` (placeholder template only). Post-design status: PASS.

Supplemental repository gates remain PASS after design:

- Manager pattern retained (`TtsManager` in backend state).
- Event-driven frontend updates retained (status-only updates in footer selector).
- Offline-first and non-blocking flow preserved by design.

## Phase 2: Planning

- Break implementation into backend manager/settings/events, frontend selector/store wiring, and Q&A trigger integration tasks.
- Include test tasks for smoke playback, hotkey-only activation, session lock behavior, and non-blocking failures.
- Include regression tasks ensuring no STT/LLM flow regressions and no visual UX drift.

## Complexity Tracking

No constitution violations or complexity exemptions required.
