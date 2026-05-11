# Implementation Plan: External Azure TTS Provider Settings

**Branch**: `020-azure-external-tts` | **Date**: 2026-02-14 | **Spec**: `specs/020-azure-external-tts/spec.md`
**Input**: Feature specification from `/specs/020-azure-external-tts/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Add a debug-surface TTS provider selector that switches between existing internal Piper-based WAV generation and a new external Azure-style TTS flow. External mode adds editable token endpoint, token API key, and TTS endpoint settings; the backend retrieves short-lived tokens via `x-api-key`, caches tokens in-memory per session, requests remote WAV audio, and routes playback through the same `TtsManager` playback path while enforcing explicit non-fallback and cancellation-on-provider-switch behavior.

## Technical Context

**Language/Version**: Rust (edition 2021, Tauri 2 backend), TypeScript/React (Vite frontend)  
**Primary Dependencies**: Tauri command/state system, existing `TtsManager`, settings store (`tauri-plugin-store`), HTTP client (`reqwest`), existing QA playback hooks in `actions.rs`  
**Storage**: Existing app settings store for non-secret endpoint values; OS-backed secure secret storage for token API key; in-memory token cache per app session  
**Testing**: `cargo test --manifest-path src-tauri/Cargo.toml` for manager/command behavior; `bun run test` (Vitest) for debug settings visibility and provider-mode UI behavior  
**Target Platform**: Cross-platform desktop (Windows/macOS/Linux) via Tauri
**Project Type**: Single desktop application (Rust backend + React frontend)  
**Performance Goals**: External playback success aligned with spec SC-003 (>=95% first-attempt with healthy services); external failures surface actionable error within 3s (SC-004)  
**Constraints**: No automatic fallback to internal mode; provider switch cancels in-flight request; token API key sent via `x-api-key`; new user-facing strings must be i18n-managed; keep debug-surface scope only  
**Scale/Scope**: One debug settings block, one provider selection state, three external connection fields, one external token lifecycle, one external synthesis request path integrated into existing TTS playback flow

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

`.specify/memory/constitution.md` currently contains placeholder template text and no enforceable project-specific constitutional principles.

Pre-Phase-0 gate result: **PASS (no explicit constitutional constraints to violate)**

Operational gates applied from repository standards and feature spec:

- Preserve existing manager/command/event architecture rather than introducing a second playback pipeline.
- Keep new settings scoped to debug surface UX (`DebugSettings`) per feature boundary.
- Keep all new UI strings i18n-compliant (no hardcoded JSX text).
- Treat token API key as secret (secure storage + masked UI).
- Keep provider behavior explicit: no silent fallback; cancel stale in-flight work on provider switch.

## Project Structure

### Documentation (this feature)

```text
specs/020-azure-external-tts/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── external-tts-provider.openapi.yaml
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── components/
│   └── settings/
│       └── debug/
│           └── DebugSettings.tsx
├── hooks/
│   └── useSettings.ts
├── i18n/
│   └── locales/
│       └── en/translation.json
└── bindings.ts

src-tauri/
└── src/
    ├── actions.rs
    ├── settings.rs
    ├── commands/
    │   └── tts.rs
    ├── managers/
    │   └── tts.rs
    └── lib.rs
```

**Structure Decision**: Keep the current single-app Tauri architecture and implement this feature as incremental additions to existing settings, commands, and `TtsManager` playback flow. No new top-level services or projects are introduced.

## Phase 0 Research Summary

- Resolved external token lifecycle, secure secret handling, and cancellation behavior in `research.md`.
- Chose an adapter strategy that adds external synthesis generation while reusing existing audio playback internals.
- Defined error handling and observability strategy aligned with explicit no-fallback behavior.

## Phase 1 Design Outputs

- Defined feature entities, validations, and transitions in `data-model.md`.
- Defined command-style API contract and emitted events in `contracts/external-tts-provider.openapi.yaml`.
- Captured local validation and regression workflow in `quickstart.md`.
- Updated agent context via `.specify/scripts/powershell/update-agent-context.ps1 -AgentType copilot`.

## Constitution Check (Post-Design)

Post-Phase-1 gate result: **PASS**

- Design preserves existing architecture and minimizes blast radius.
- Debug-only scope is maintained for new provider settings UI.
- Secret handling and explicit failure semantics are represented in contracts and data model.
- No constitutional exemptions are required.

## Complexity Tracking

| Violation | Why Needed                                                   | Simpler Alternative Rejected Because |
| --------- | ------------------------------------------------------------ | ------------------------------------ |
| None      | No constitutional violations requiring complexity exemptions | N/A                                  |
