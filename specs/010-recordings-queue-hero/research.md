# Research: Recordings Queue Review Surface

## Decision 1: Use existing frontend stack (React + Tailwind)

- **Decision**: Implement UI changes in the existing React/TypeScript frontend with Tailwind styles.
- **Rationale**: The Recordings page is already in the React UI; reusing the current stack minimizes risk and avoids backend impact.
- **Alternatives considered**: Creating new backend-driven layouts or separate UI framework (rejected as unnecessary for a UI polish feature).

## Decision 2: No new storage or backend APIs

- **Decision**: Do not introduce new storage, data models, or backend endpoints for this feature.
- **Rationale**: Requirements focus on presentation and workflow clarity using existing recording data.
- **Alternatives considered**: Adding persistence for queue ordering or review state (deferred; not required by the spec).

## Decision 3: Hero prioritization uses FIFO clarifications

- **Decision**: The hero highlights the oldest unanswered question across all recordings.
- **Rationale**: FIFO keeps the queue predictable and aligns with work queue expectations.
- **Alternatives considered**: Newest-first or most-questions-first ordering (rejected per spec clarification).
