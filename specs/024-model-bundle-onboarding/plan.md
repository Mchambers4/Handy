# Implementation Plan: BP Notes Onboarding Model Bundle Install

**Branch**: `024-model-bundle-onboarding` | **Date**: 2026-02-15 | **Spec**: `specs/024-model-bundle-onboarding/spec.md`
**Input**: Feature specification from `/specs/024-model-bundle-onboarding/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Replace onboarding’s three separate model downloads with one authenticated `models.zip` bundle install flow that emits phase-based diagnostics, safely extracts into app data root with ZipSlip protection, validates required folders, applies deterministic overwrite semantics, and handles bounded retries and recovery actions. The implementation uses existing Tauri command/event patterns and React onboarding state handling, with explicit test coverage for secure extraction, retry/failure behavior, and state transitions.

## Technical Context

**Language/Version**: Rust 2021 (Tauri backend), TypeScript + React (Vite frontend)  
**Primary Dependencies**: Tauri command/event system, reqwest networking, zip archive handling in backend, serde/specta bindings, Zustand onboarding state, i18next UI localization  
**Storage**: Filesystem under Tauri app-data directory (`models/`, `tts_models/`, `llm_models/`, temporary downloads)  
**Testing**: `cargo test --manifest-path src-tauri/Cargo.toml` for backend unit/integration tests, Vitest for frontend state/UI tests, `bun run lint`, `bunx tsc --noEmit`  
**Target Platform**: Cross-platform desktop via Tauri (Windows/macOS/Linux)
**Project Type**: Single desktop application (Rust backend + React frontend)  
**Performance Goals**: Continuous progress feedback during download/extract; extraction/validation complete within normal onboarding tolerances for bundle size without UI lockups  
**Constraints**: ZipSlip prevention mandatory; no API key logging; SAS URL session-only handling; bounded per-phase retries; silent user handling for cleanup-delete failures with diagnostics  
**Scale/Scope**: One end-to-end bundle install command + onboarding state updates + diagnostic events + focused backend/frontend tests for success/failure/repair paths

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

`.specify/memory/constitution.md` currently contains placeholder template text and no enforceable project-specific constitutional rules.

Pre-Phase-0 gate result: **PASS (no explicit constitutional constraints to violate)**

Operational gates applied for this feature:

- Preserve existing onboarding flow shape outside the model-download replacement scope.
- Preserve backend API contracts and existing auth scheme usage.
- Enforce security constraints from spec (ZipSlip prevention, no API key logs, SAS URL not persisted).
- Emit structured phase diagnostics with correlation support for field triage.
- Maintain i18n compliance for any user-visible frontend copy changes.

## Project Structure

### Documentation (this feature)

```text
specs/024-model-bundle-onboarding/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── model-bundle.openapi.yaml
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── App.tsx
├── components/
│   └── onboarding/
├── hooks/
└── i18n/
    └── locales/

src-tauri/
└── src/
    ├── commands/
    ├── managers/
    ├── lib.rs
    └── settings.rs

src-tauri/tests/
├── telemetry/
└── onboarding/
```

**Structure Decision**: Keep the existing single Tauri app architecture and implement bundle install behavior within current backend command/manager paths and existing React onboarding flow components/state management.

## Phase 0 Research Summary

- Chosen overwrite policy: in-place replacement for matching files, preserve non-conflicting files.
- Chosen version policy: server-returned package version is authoritative.
- Chosen cleanup policy: deletion attempted after success; deletion failure is diagnostics-only and non-blocking for user success.
- Chosen retry policy: bounded per phase, then explicit re-download restart required.
- Chosen extraction policy: safe root mapping into app-data with strict path normalization/containment checks.

## Phase 1 Design Outputs

- Defined install attempt, progress/error event envelopes, and validation entities in `data-model.md`.
- Defined onboarding bundle-install command contract and event payload schemas in `contracts/model-bundle.openapi.yaml`.
- Captured local validation workflow and failure-path verification in `quickstart.md`.
- Updated agent context via `.specify/scripts/powershell/update-agent-context.ps1 -AgentType copilot`.

## Constitution Check (Post-Design)

Post-Phase-1 gate result: **PASS**

- Design remains within current Tauri + React architecture and feature scope.
- Security and diagnostics gates from clarified spec are explicitly represented in models/contracts.
- No explicit constitution principles are currently defined in repository constitution file.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed                                        | Simpler Alternative Rejected Because |
| --------- | ------------------------------------------------- | ------------------------------------ |
| None      | No constitutional violations requiring exemptions | N/A                                  |

## Final Verification Notes

- Added backend onboarding tests for success, ZipSlip rejection, failure classification, retry budgets, and diagnostics payload schema.
- Added frontend onboarding tests for success flow, error-action rendering, and telemetry event listener handling.
- Updated onboarding implementation to include phase-specific error mapping, retry/re-download state transitions, and correlation-id propagation.
- Per current execution constraints, full long-running command verification (`tauri dev` / broad test suites) was not executed in this pass.
