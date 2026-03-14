# Implementation Plan: Officer Review & Finalize Workflow

**Branch**: `025-officer-review-finalize` | **Date**: 2026-02-28 | **Spec**: `specs/025-officer-review-finalize/spec.md`
**Input**: Feature specification from `/specs/025-officer-review-finalize/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Implement an append-only report versioning workflow on the Recordings detail screen so officers can review transcript and Q&A, generate/update drafts, save manual edits, finalize into immutable final versions, and submit pass-on stubs without overwriting prior versions. The plan introduces a new SQLite `report_versions` table, Tauri commands/events for version lifecycle and pass-on status, and React state/UI updates that enforce safe edit/finalize/send behavior with explicit officer-facing language.

## Technical Context

**Language/Version**: Rust 2021 (Tauri backend), TypeScript + React (Vite frontend)  
**Primary Dependencies**: Tauri command/event system, SQLite persistence layer in backend history manager, serde/specta bindings, React hooks/stores, i18next UI localization  
**Storage**: SQLite database (new `report_versions` table plus indexes; existing history entry table linkage)  
**Testing**: `cargo test --manifest-path src-tauri/Cargo.toml` for migration/manager tests, Vitest for UI/store behavior where applicable, `bun run lint`, `bunx tsc --noEmit`  
**Target Platform**: Cross-platform desktop via Tauri (Windows/macOS/Linux)
**Project Type**: Single desktop application (Rust backend + React frontend)  
**Performance Goals**: Report version list/get operations return within normal local SQLite interaction time and keep UI interactions responsive during draft/update/finalize/send flows  
**Constraints**: Never overwrite existing versions; finalized versions read-only; explicit Save Draft persistence (no autosave spam); newest-first version ordering; pass-on duplicate prevention while queued  
**Scale/Scope**: One recording detail workflow with per-history-entry version chains, command/event plumbing, migration, bindings, and focused tests for versioning/finalize/list/get behavior

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

`.specify/memory/constitution.md` currently contains placeholder template content and no enforceable project-specific constitutional principles.

Pre-Phase-0 gate result: **PASS (no explicit constitutional constraints to violate)**

Operational gates applied for this feature:

- Preserve append-only report history invariant (no in-place mutation of stored versions).
- Keep officer-facing language consistent with approved copy list and i18n flow.
- Keep pass-on implementation stubbed locally (no external network integration in this scope).
- Maintain compatibility with existing Recordings detail architecture and history entry ownership.
- Add focused automated verification for migration, version increments, finalize semantics, and list/get ordering/status.

## Project Structure

### Documentation (this feature)

```text
specs/025-officer-review-finalize/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── report-versions.openapi.yaml
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── components/
│   └── settings/
├── hooks/
├── stores/
└── i18n/

src-tauri/
└── src/
    ├── commands/
    ├── managers/
    ├── lib.rs
    └── settings.rs

src-tauri/tests/
└── report_versions/
```

**Structure Decision**: Keep the existing single Tauri app architecture. Implement report version persistence and pass-on stubs in backend command/manager/migration paths, then wire Recordings detail UI/hooks/stores to new commands/events and updated labels.

## Phase 0 Research Summary

- Use append-only report version records for all generated/manual/final outputs.
- Finalize always creates a new final version cloned from selected/latest draft.
- Derive current selection by highest `version_number`; no current pointer field required.
- Manual persistence uses explicit Save Draft; no background autosave persistence.
- Version selector is newest-first to match officer workflow.
- Pass-on resend only allowed after terminal non-queued status.

## Phase 1 Design Outputs

- Defined report version entities, lifecycle transitions, and validation rules in `data-model.md`.
- Defined command-style API contract and event payload schemas in `contracts/report-versions.openapi.yaml`.
- Captured end-to-end local verification workflow in `quickstart.md`.
- Updated agent context via `.specify/scripts/powershell/update-agent-context.ps1 -AgentType copilot`.

## Constitution Check (Post-Design)

Post-Phase-1 gate result: **PASS**

- Design enforces append-only version history and final read-only behavior.
- Design remains within scoped desktop app architecture and avoids out-of-scope backend integrations.
- No explicit constitution principles are currently defined in repository constitution file.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed                                        | Simpler Alternative Rejected Because |
| --------- | ------------------------------------------------- | ------------------------------------ |
| None      | No constitutional violations requiring exemptions | N/A                                  |

## Final Verification Outcomes (2026-02-28)

Executed targeted verification for US1/US2/US3 behaviors:

- `bunx tsc --noEmit` → **PASS**
- `bunx vitest run src/test/history/reviewUpdateDraftVersioning.test.tsx src/test/history/passOnStatusFlow.test.tsx --reporter=verbose` → **PASS** (3 tests)
- `cargo check --manifest-path src-tauri/Cargo.toml` → **PASS**
- `cargo test --manifest-path src-tauri/Cargo.toml report_versions_pass_on -- --nocapture` → **COMPILE PASS / RUNTIME BLOCKED**

Known environment blocker:

- Windows runtime test execution exits with `STATUS_ENTRYPOINT_NOT_FOUND (0xc0000139)` for Rust test binaries in this environment.
- This blocker affects runtime execution validation but does not affect successful compilation or frontend verification outcomes.
