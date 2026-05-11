# Phase 0 Research — Archives (No Deletion) + Archive List View

## Decision 1: Represent archive state with nullable `archived_at`

- Decision: Add `archived_at INTEGER NULL` to `transcription_history`; `NULL` means active, non-null epoch timestamp means archived.
- Rationale: Matches preferred product/data requirement and keeps restore flow simple (`NULL` on unarchive).
- Alternatives considered:
  - Boolean `is_archived` only (rejected: loses archive-time sort semantics).
  - Separate archive table (rejected: adds move/restore complexity and FK risk for MVP).

## Decision 2: Add `updated_at` and deterministic ordering keys

- Decision: Add `updated_at INTEGER NOT NULL` (backfilled from existing `timestamp`) and sort archive list by `archived_at DESC, updated_at DESC`.
- Rationale: Meets clarified deterministic ordering requirement and stabilizes pagination under ties.
- Alternatives considered:
  - Sort on `archived_at` only (rejected: unstable tie ordering).
  - Tie-break by `id` only (rejected by clarification in favor of `updated_at`).

## Decision 3: Add archive-focused indexes for listing performance

- Decision: Add indexes on `archived_at` and composite `(archived_at, updated_at)` (plus implicit row id ordering).
- Rationale: Supports fast archived filtering + ordering with low migration risk.
- Alternatives considered:
  - No indexes (rejected: poor scan performance at 5k+ archive rows).
  - Full-text index expansion in this phase (rejected: unnecessary complexity for MVP).

## Decision 4: Replace delete path with idempotent archive/unarchive commands

- Decision: Replace transcript delete command usage with `archive`/`unarchive` commands that are idempotent and return clear not-found errors for missing IDs.
- Rationale: Enforces no-deletion policy while preserving safe repeated-click behavior.
- Alternatives considered:
  - Keep delete backend command but hide in UI (rejected: violates acceptance criteria).
  - Non-idempotent mutation semantics (rejected: poor UX with duplicate clicks/retries).

## Decision 5: Keep History default exclusion; add explicit Archive surface only

- Decision: Keep existing History behavior excluding archived by default and do not add an “Include archived” History toggle in this feature.
- Rationale: Matches clarified scope and reduces UX complexity.
- Alternatives considered:
  - Add History toggle now (rejected by clarification).
  - Backend-only include-archived flag without use (deferred; no user value in this scope).

## Decision 6: Archived search behavior is case-sensitive over full transcript text

- Decision: Archive query filtering uses case-sensitive match semantics against transcript text fields.
- Rationale: Explicitly chosen during clarification; keeps behavior testable and deterministic.
- Alternatives considered:
  - Case-insensitive title/snippet search (rejected by clarification).
  - Prefix-only title search (rejected: insufficient recall).

## Decision 7: Use existing event invalidation pattern (`history-updated`)

- Decision: After archive/unarchive, emit existing history update event and refresh affected list views (History and Archive).
- Rationale: Aligns with current architecture and minimizes new event surface.
- Alternatives considered:
  - Add dedicated archive event channel (rejected for MVP simplicity).
  - Full optimistic-only local cache mutation (rejected: higher reconciliation risk).

## Decision 8: Pagination model for MVP remains offset + fixed size 50

- Decision: Archive list request uses `offset` and fixed `limit = 50`; UI exposes prev/next only.
- Rationale: Satisfies feature requirement and keeps command/UI simple.
- Alternatives considered:
  - User-selectable page sizes (rejected by clarification).
  - Keyset/cursor pagination (deferred; can be added later if scale exceeds MVP bounds).

## Resolved Technical Context

- Language/runtime stack: resolved (Rust + Tauri backend, React/TypeScript frontend).
- Storage model and migration path: resolved (`archived_at`, `updated_at`, indexes, additive migration).
- Command semantics and errors: resolved (idempotent archive/unarchive + clear missing-ID errors).
- Pagination/sorting/search behavior: resolved (fixed size 50, deterministic sort, case-sensitive full-text filter).
- Invalidation behavior: resolved (existing `history-updated` event pattern).
