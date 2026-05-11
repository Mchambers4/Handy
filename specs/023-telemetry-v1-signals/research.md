# Phase 0 Research — BP Notes Diagnostic Logging Signals (Telemetry v1)

## Decision 1: Use closed enum sets for telemetry classification

- Decision: Treat `level`, `stage`, and `outcome` as closed Telemetry v1 enums.
- Rationale: Prevents contract drift, improves UI filter reliability, and enables deterministic tests across backend and frontend bindings.
- Alternatives considered:
  - Open/implementation-defined enums (rejected: inconsistent behavior and weaker compatibility checks).
  - Partially open enums with extensions (rejected: creates ambiguity in filters and analytics).

## Decision 2: Persist a bounded local telemetry buffer across restarts

- Decision: Persist telemetry locally with ring-buffer retention semantics and oldest-first eviction.
- Rationale: Preserves troubleshooting continuity without unbounded growth and satisfies clarified retention expectations.
- Alternatives considered:
  - Session-only memory (rejected by clarification: loses diagnostics on restart).
  - Unbounded local logs (rejected: storage growth and privacy risk).

## Decision 3: Enforce privacy-safe context via allowlist + truncation

- Decision: Accept only predefined safe context keys, drop unknown keys, and truncate long values before storage/display.
- Rationale: Reduces accidental sensitive-data leakage while preserving useful diagnostic metadata.
- Alternatives considered:
  - Freeform context with developer discipline (rejected: high leakage risk).
  - Heuristic redaction only (rejected: non-deterministic and hard to validate).
  - Disable context entirely (rejected: materially lowers diagnostic utility).

## Decision 4: Guarantee deterministic event ordering for reads and exports

- Decision: Order by ascending `ts` and tie-break by ingestion sequence.
- Rationale: Stabilizes grouped timelines, export reproducibility, and test assertions under concurrent emissions.
- Alternatives considered:
  - Best-effort ordering (rejected: flaky triage and tests).
  - Ingestion-only order (rejected: weaker temporal readability).

## Decision 5: Export selected sessions as pretty-printed JSON array

- Decision: Use one pretty-printed JSON array file per selected session export.
- Rationale: Matches current UI use-case, is human-readable, and easiest for support sharing and fixture replay.
- Alternatives considered:
  - NDJSON only (rejected: less convenient for ad-hoc review).
  - Dual-format support (deferred: unnecessary scope for v1).

## Decision 6: Instrument existing lifecycle pathways instead of adding a new service

- Decision: Emit Telemetry v1 events from existing managers/commands and runtime boundaries.
- Rationale: Reuses stable architecture, minimizes migration risk, and aligns with incremental delivery.
- Alternatives considered:
  - Standalone telemetry microservice/process (rejected: unnecessary complexity).
  - File tailing bridge from external logger (rejected: weak structure/privacy guarantees).

## Decision 7: Baseline telemetry capacity and retrieval behavior

- Decision: Default retention cap is 2000 events with configurable bounds; query interface supports bounded retrieval by time, level, stage, session, and limit.
- Rationale: Matches clarified spec and balances diagnostic depth with responsiveness.
- Alternatives considered:
  - Very small cap (<500) (rejected: insufficient debugging context).
  - Very large default cap (>10k) (rejected: avoid unnecessary memory/storage pressure in v1).
