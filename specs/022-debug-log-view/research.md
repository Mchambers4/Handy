# Phase 0 Research — In-App Debug Log View

## Decision 1: Keep diagnostics in-memory per session only

- Decision: Use an in-memory session buffer for log events; do not persist logs across app restarts.
- Rationale: Matches clarified requirement (session-only), reduces privacy risk, and keeps MVP implementation minimal.
- Alternatives considered:
  - Persistent local storage (rejected: out of scope and adds retention/compliance concerns).
  - Export-based persistence only (rejected for now: no export requirement in this feature).

## Decision 2: Normalize severity to fixed enum

- Decision: Normalize all visible log severities to `debug`, `info`, `warn`, `error`.
- Rationale: Produces predictable filtering and avoids inconsistent severity vocabularies from multiple sources.
- Alternatives considered:
  - Unbounded custom severities (rejected: weak filter consistency).
  - Extended enum with `trace/fatal` (deferred: unnecessary for current spec).

## Decision 3: Use a flat tag taxonomy

- Decision: Maintain a single flat selectable tag list (no parent-child category UI).
- Rationale: Matches clarification and keeps filtering UI simple while still covering feature/operational/architectural concerns.
- Alternatives considered:
  - Two-level taxonomy (rejected by clarification).
  - Category-only tagging (rejected: too coarse for diagnostics).

## Decision 4: Deterministic multi-select filter semantics

- Decision: Apply OR matching within selected severities and selected tags, then AND between severity and tag groups.
- Rationale: Aligns with common log tool behavior and explicit clarification; easy to test and communicate.
- Alternatives considered:
  - Single-select only (rejected: insufficient for real diagnostics).
  - AND-within-group matching (rejected: unintuitive and overly restrictive).

## Decision 5: Bounded in-memory buffer with oldest-first eviction

- Decision: Enforce a hard-cap session buffer; when full, evict oldest events and keep newest events.
- Rationale: Preserves current diagnostic relevance under spikes while preventing unbounded memory growth.
- Alternatives considered:
  - Unbounded buffer (rejected: memory risk).
  - Drop new events when full (rejected: loses current troubleshooting signal).
  - Sampling-based retention (rejected: lowers deterministic debuggability).

## Decision 6: Source events from existing diagnostic pipeline

- Decision: Reuse existing internal diagnostic events and route them to a Logs-view contract instead of introducing a new telemetry subsystem.
- Rationale: Keeps architecture aligned with current manager/command/event patterns and minimizes risk.
- Alternatives considered:
  - New dedicated logging service/process (rejected: unnecessary complexity for in-app debug tooling).
  - File tailing bridge (rejected: conflicts with session-only requirement).

## Decision 7: Define baseline operational bounds for planning

- Decision: Plan against a default in-memory cap of 5,000 events with UI-friendly update behavior; treat cap as implementation constant validated in tasks.
- Rationale: Provides concrete sizing for design/testing while preserving bounded-memory guarantees.
- Alternatives considered:
  - No explicit cap target in plan (rejected: leaves performance/validation undefined).
  - Very small cap (<500) (rejected: too little context for real debugging sessions).

## Resolved Technical Context

- Buffer persistence model: resolved (session-only in-memory).
- Severity normalization: resolved (fixed enum).
- Tag taxonomy shape: resolved (flat list).
- Filter behavior: resolved (OR within sets, AND across sets).
- High-volume handling: resolved (bounded buffer + oldest eviction).
- Integration pattern: resolved (reuse existing internal diagnostics/event flow).
- Planning baseline for scale: resolved (default cap target 5,000 events).
