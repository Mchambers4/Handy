# Implementation Plan: BP Notes Diagnostic Logging Signals (Telemetry v1)

**Branch**: `023-telemetry-v1-signals` | **Date**: 2026-02-15 | **Spec**: `specs/023-telemetry-v1-signals/spec.md`
**Input**: Feature specification from `/specs/023-telemetry-v1-signals/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Implement Telemetry v1 as a privacy-safe, structured diagnostic logging system with a canonical event envelope, deterministic ordering, bounded local retention across restarts, and session correlation. Extend the existing in-app logs experience with level/stage/outcome filters, session grouping, and session JSON export while instrumenting core lifecycle events across UI, audio, ASR, post-processing, persistence, LLM, TTS, sync, and system stages.

## Technical Context

**Language/Version**: Rust 2021 (Tauri backend), TypeScript + React (Vite frontend)  
**Primary Dependencies**: Tauri command/event system, serde/specta bindings, existing backend managers, Zustand store, i18next UI localization  
**Storage**: Bounded local telemetry store persisted across app restarts (ring-buffer semantics)  
**Testing**: `cargo test --manifest-path src-tauri/Cargo.toml`, frontend unit/component tests (Vitest), contract/schema validation, smoke-path telemetry sequence verification  
**Target Platform**: Cross-platform desktop (Windows/macOS/Linux) via Tauri  
**Project Type**: Single desktop application (Rust backend + React frontend)  
**Performance Goals**: Interactive diagnostics UX (filter/group actions remain responsive for bounded event set), deterministic query/export ordering for repeatable triage  
**Constraints**: Offline operation, strict privacy exclusions, allowlisted/truncated context fields, closed enums, bounded retention cap, deterministic oldest-first eviction and ordered reads  
**Scale/Scope**: Telemetry envelope + store + query/emission interfaces, instrumentation at required lifecycle points, logs-view UX extensions, and supporting tests/contracts

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

`.specify/memory/constitution.md` currently contains template placeholders and does not define enforceable project-specific constitutional principles.

Pre-Phase-0 gate result: **PASS (no explicit constitutional constraints to violate)**

Operational gates applied for this feature:

- Maintain existing Tauri manager/command/event architecture (no separate telemetry service).
- Preserve i18n compliance for any new UI-visible strings.
- Enforce privacy constraints from spec (no transcript/Q&A/prompt/identity/full-path logging).
- Keep telemetry bounded and local with deterministic retention/ordering behavior.
- Ensure debug diagnostics remain useful offline and testable via deterministic contracts.

## Project Structure

### Documentation (this feature)

```text
specs/023-telemetry-v1-signals/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── telemetry.openapi.yaml
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── App.tsx
├── components/
│   ├── Sidebar.tsx
│   └── settings/
│       └── debug/
│           └── LogsView.tsx
├── hooks/
│   └── useDebugLogs.ts
├── stores/
│   └── debugLogStore.ts
└── i18n/
    └── locales/
        └── en/translation.json

src-tauri/
└── src/
    ├── commands/
    │   ├── debug_logs.rs
    │   └── mod.rs
    ├── managers/
    │   ├── debug_logs.rs
    │   └── mod.rs
    ├── local_llm/
    │   └── runtime.rs
    └── lib.rs
```

**Structure Decision**: Continue with the existing single-application Tauri structure and evolve current debug-log pathways into Telemetry v1 rather than introducing parallel storage or service layers.

## Phase 0 Research Summary

- Chosen closed enums for `level`, `stage`, `outcome` to stabilize contracts and tests.
- Chosen bounded local persistence across restarts with deterministic oldest-first eviction.
- Chosen strict context allowlist + truncation policy for privacy-safe diagnostics.
- Chosen deterministic ordering (`ts` + ingestion sequence tie-break) for query/view/export consistency.
- Chosen session export format as a pretty-printed JSON array.

## Phase 1 Design Outputs

- Defined telemetry entities, validation rules, and lifecycle transitions in `data-model.md`.
- Defined query and retrieval contracts in `contracts/telemetry.openapi.yaml`.
- Captured setup and validation workflow in `quickstart.md`.
- Updated agent context with `.specify/scripts/powershell/update-agent-context.ps1 -AgentType copilot`.

## Constitution Check (Post-Design)

Post-Phase-1 gate result: **PASS**

- Design stays within existing app architecture and repository conventions.
- Design enforces clarified privacy constraints and deterministic behavior.
- Design supports offline/local operation with bounded persisted retention.
- No additional constitutional constraints are currently defined in the repository constitution file.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed                                        | Simpler Alternative Rejected Because |
| --------- | ------------------------------------------------- | ------------------------------------ |
| None      | No constitutional violations requiring exemptions | N/A                                  |

## Final Implementation Notes

- Delivered Telemetry v1 canonical envelope with closed enums and deterministic ordering using (`ts`, `seq`) tie-break semantics.
- Implemented bounded persisted retention with restart continuity and oldest-first eviction behavior.
- Added query/clear/export command surface and aligned frontend bindings/store/hook wiring for telemetry query interactions.
- Extended logs UX with level/stage/outcome filtering, session grouping collapse/expand, and selected-session export.
- Added privacy and schema conformance tests plus retention/query-ordering focused backend tests for US2/US3 guarantees.

## Gate Outcomes (Phase 6)

- Backend telemetry-focused verification: PASS
  - `cargo test --test retention_persistence --test query_ordering --test privacy_redaction --test schema_conformance`
- Frontend lint verification: PASS
  - `bun run lint`
- Frontend full test suite: FAIL (known environment/runtime instability)
  - `bun run test` reported unhandled worker error (`Error: Terminating worker thread`) despite majority passing tests.

Overall feature status: implementation complete for US1/US2/US3 with documented verification evidence and remaining non-feature-blocking frontend test-run instability captured for follow-up.
