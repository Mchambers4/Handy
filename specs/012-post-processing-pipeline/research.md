# Research

## Decision: Preserve existing pipeline and swap LLM engine only

- **Decision**: Keep the Cleanup → Q&A Loop → Report flow and UI intact; swap the LLM backend from local llama-server to a remote OpenAI-compatible provider when external providers are selected.
- **Rationale**: The spec explicitly limits scope to an engine swap; preserving UI and pipeline avoids regressions.
- **Alternatives considered**: Rebuilding the Q&A flow or adding new prompt types, rejected as out of scope.

## Decision: External providers run the full pipeline

- **Decision**: External providers execute Cleanup, Q&A, and Report in the same order as Internal.
- **Rationale**: Consistent behavior across providers simplifies debugging and user expectations.
- **Alternatives considered**: Partial pipelines (Cleanup-only or Report-only) were rejected.

## Decision: Fail fast on post-processing errors

- **Decision**: If any post-processing step fails, surface an error and do not output transcription.
- **Rationale**: The workflow requires each step to function; failing fast avoids mixing incomplete output.
- **Alternatives considered**: Fallback to the original transcript, rejected per clarification.

## Decision: Limit Q&A loop to two rounds

- **Decision**: Stop the Q&A loop after at most two rounds, then proceed to Report.
- **Rationale**: Aligns with the clarified maximum and keeps interactions bounded.
- **Alternatives considered**: Unlimited or longer loops, rejected due to latency and UX concerns.
