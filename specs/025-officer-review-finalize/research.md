# Phase 0 Research — Officer Review & Finalize Workflow

## Decision 1: Use append-only report version records for all changes

- Decision: Every generated update, manual save, editable copy, and finalize action creates a new `report_versions` row.
- Rationale: This enforces “never overwrite officer edits,” preserves full audit history, and keeps rollback/view-history straightforward.
- Alternatives considered:
  - In-place updates to current draft (rejected: violates non-overwrite safety requirement).
  - Mixed strategy (append for some actions, mutate for others) (rejected: inconsistent behavior and harder to reason about).

## Decision 2: Finalize creates a new final version cloned from draft

- Decision: `finalize_report_version` creates a new version with status `final` based on selected/latest draft content.
- Rationale: Explicit finalization snapshot improves audit integrity and keeps source draft immutable.
- Alternatives considered:
  - Mark selected draft as `final` in place (rejected: loses immutable transition history detail).
  - Keep separate final table (rejected: unnecessary schema complexity).

## Decision 3: Derive current version as max version number

- Decision: Do not add `current_report_version_id`; derive current by highest `version_number` per `history_entry_id`.
- Rationale: Avoids history schema changes and pointer drift while preserving deterministic selection.
- Alternatives considered:
  - Add pointer field on history entry (rejected: extra mutation path and sync risk).
  - Derive by latest timestamp (rejected: tie/clock edge cases vs strict numeric ordering).

## Decision 4: Manual edits persist only on explicit Save Draft

- Decision: Require explicit `Save Draft` to create new manual versions; do not autosave persisted versions.
- Rationale: Prevents version spam and gives officers deliberate control over audit snapshots.
- Alternatives considered:
  - Debounced autosave persisted as versions (rejected: excessive version churn).
  - Hybrid local autosave + persisted on navigation (rejected: additional UX/state complexity for this scope).

## Decision 5: Version selector ordering is newest-first

- Decision: List versions by descending `version_number` (`Version N` to `Version 1`).
- Rationale: Officers usually work on latest versions; newest-first minimizes navigation friction.
- Alternatives considered:
  - Oldest-first (rejected: slower access to active report state).
  - Group by final/draft first (rejected: adds unnecessary sorting complexity in MVP scope).

## Decision 6: Pass-on remains a local stub with evented status

- Decision: `submit_pass_on(history_entry_id, final_version_id)` returns queued status and emits pass-on status event; no external network call.
- Rationale: Meets current scope while preserving end-to-end plumbing for UI readiness.
- Alternatives considered:
  - Skip pass-on command until backend exists (rejected: delays UI and workflow integration).
  - Implement provisional external call now (rejected: explicitly out of scope and unstable contract risk).

## Decision 7: Resend allowed only after terminal non-queued statuses

- Decision: Disable repeat send while status is `queued`; allow resubmission when status becomes terminal non-queued (for example `failed`/`cancelled`).
- Rationale: Prevents duplicate handoff while enabling operator recovery.
- Alternatives considered:
  - Never allow resend (rejected: blocks recovery for failures).
  - Always allow resend (rejected: duplicate queue risk and operator confusion).

## Decision 8: Versioning tests focus on migration, numbering, finalize, list/get behavior

- Decision: Add minimal backend-focused automated tests covering schema creation, per-entry incrementing, finalize outcome, and ordered retrieval semantics.
- Rationale: Matches acceptance criteria with highest confidence for data integrity behavior.
- Alternatives considered:
  - UI-only tests for version behavior (rejected: insufficient confidence in persistence rules).
  - Broad full-stack E2E suite in this phase (rejected: too large for scoped planning increment).
