# Phase 0 Research — History screen refactor: split large component safely (pass 1)

## Decision 1: Presentational-first extraction (controller logic stays in place)

- Decision: Extract JSX-heavy UI sections into smaller modules while keeping orchestration, effects, and side-effect ordering in `HistorySettings` and `HistoryEntryComponent`.
- Rationale: This minimizes behavior drift risk and aligns with the explicit pass-1 non-goal of moving controller logic into hooks.
- Alternatives considered:
  - Full controller + presentation split in one pass (rejected: higher regression risk and wider diff).
  - No extraction in pass 1 (rejected: fails maintainability and file-size goals).

## Decision 2: Mandatory extraction scope is hero + queue-group rendering

- Decision: Extract both active-hero rendering and queue-group rendering into dedicated presentational modules.
- Rationale: Satisfies clarified minimum scope and ensures meaningful size reduction while preserving behavior.
- Alternatives considered:
  - Queue-group extraction only (rejected: weaker size/cognitive-load reduction).
  - Arbitrary extraction target (rejected: unclear acceptance boundary).

## Decision 3: Consolidate queue-group mapping through one reusable section renderer

- Decision: Replace repeated per-group map blocks with a shared queue-group rendering path that receives group label and entry list.
- Rationale: Removes duplication while preserving existing grouping order and section labels.
- Alternatives considered:
  - Keep duplicated blocks with minor cleanup (rejected: does not materially reduce duplication).
  - Dynamic reorder logic by metadata map (rejected: risks accidental ordering changes).

## Decision 4: Keep exact `HistoryEntryComponent` + ref-handle public contract

- Decision: Preserve exported names and call signatures for `HistoryEntryComponent` and `HistoryEntryActionsHandle` exactly.
- Rationale: Prevents downstream breakage and meets clarified contract-compatibility requirement.
- Alternatives considered:
  - Behavior-only compatibility with renamed types (rejected: breaks external imports/usages).
  - Additive API changes in pass 1 (rejected: unnecessary scope increase).

## Decision 5: Preserve integration contract and timing semantics verbatim

- Decision: Keep Tauri command/event names, payloads, and polling cadence unchanged (including 500ms recording poll interval).
- Rationale: These are explicit acceptance constraints and central to runtime parity.
- Alternatives considered:
  - Event/poll normalization during refactor (rejected: out of scope and behavior risk).
  - Deferred cleanup changes mixed into pass 1 (rejected: increases uncertainty).

## Decision 6: Preserve keyboard/focus/a11y semantics through extraction boundaries

- Decision: Keep all existing roles, aria attributes, keyboard handlers, and focus restoration behavior unchanged when moving JSX.
- Rationale: Accessibility parity is a hard constraint and user-visible behavior expectation.
- Alternatives considered:
  - Rework menu/focus management during extraction (rejected: high interaction regression risk).
  - Remove structural semantics for simplification (rejected: accessibility regression).

## Decision 7: Validate parity with user-visible smoke flows, not internal traces

- Decision: Acceptance verification focuses on user-visible outcomes for selection, interview flow, report versioning, and pass-on actions.
- Rationale: Clarified requirement explicitly excludes internal sequence-trace matching.
- Alternatives considered:
  - Internal call-sequence snapshot tests as hard acceptance (rejected: brittle and not required).
  - No parity checks beyond compile/lint (rejected: insufficient confidence).

## Baseline Metrics (Phase 2)

- `HistorySettings.tsx` measured line count: **2826** lines on 2026-03-01 after foundational queue-rendering wiring changes.
- Parity intent: no user-visible behavior changes; extraction-only mechanics in progress.

## Progress Metrics (Phase 4)

- `HistorySettings.tsx` measured line count: **2294** lines on 2026-03-01 after entry panel extraction.
- Reduction from Phase 2 baseline (2826): **532 lines (~18.8%)**.
- Reduction target status for >=30% threshold: **not yet met** in this phase.

## Progress Metrics (Phase 5)

- `HistorySettings.tsx` measured line count: **1148** lines on 2026-03-01 after extracting `HistoryEntryComponent` into its own module and keeping export compatibility.
- Reduction from Phase 2 baseline (2826): **1678 lines (~59.4%)**.
- Reduction target status for >=30% threshold: **met**.
