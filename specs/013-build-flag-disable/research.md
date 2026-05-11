# Research

## Decision 1: Cargo Feature Flag for Internal LLM

- Decision: Use a Cargo feature flag (e.g., `internal-llm`) to control building and compiling internal local LLM artifacts.
- Rationale: Cargo features provide a build-time toggle that cleanly excludes code and build steps, preventing linking failures when llama.cpp is unavailable.
- Alternatives considered: Environment variable checks in build.rs only; runtime-only flags.

## Decision 2: Provider Availability and Fallback

- Decision: When the feature flag is disabled, mark Internal as unavailable and fall back to the first available external provider.
- Rationale: Prevents broken selections while preserving external workflows without requiring manual user intervention.
- Alternatives considered: Hard-disable post-processing entirely; keep Internal selectable but error at runtime.

## Decision 3: UI Messaging for Disabled Internal Provider

- Decision: Inform users when Internal is disabled and their selection is changed.
- Rationale: Avoids silent behavior changes and reduces support issues.
- Alternatives considered: Silent fallback; blocking modal on open.

## Decision 4: Build Script Gating

- Decision: Guard the llama.cpp build step behind the Cargo feature flag and exclude related build outputs when disabled.
- Rationale: Ensures the build does not invoke CMake or require submodule presence on macOS.
- Alternatives considered: Always build and ignore failures; conditionally skip only on macOS.
