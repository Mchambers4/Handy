# Phase 0 Research — First-Run Model Provisioning Gate

## Decision 1: Use a dedicated startup provisioning orchestrator over ad-hoc per-manager startup side effects

- Decision: Add a single boot orchestration flow (new boot-provisioning service/manager) that coordinates STT, LLM, and TTS readiness and emits unified lifecycle state.
- Rationale: Existing managers already expose category-specific download/install logic and events; a coordinator prevents race conditions and fragmented startup outcomes.
- Alternatives considered:
  - Let each manager auto-download independently at startup (rejected: hard to gate UI deterministically and aggregate failures).
  - Keep onboarding-only model download logic (rejected: does not satisfy self-healing on subsequent startups).

## Decision 2: Keep manager ownership by category and compose rather than merge managers

- Decision: Reuse `ModelManager`, `LlmModelManager`, and `TtsManager` as category executors, with orchestration above them.
- Rationale: Minimizes regression risk and preserves existing command/event contracts already used by frontend.
- Alternatives considered:
  - Replace all model managers with one monolithic manager (rejected: high migration risk and broad blast radius).

## Decision 3: Readiness definition requires both artifact existence and category probe

- Decision: Category readiness = required files/identity markers present + lightweight category-specific probe succeeds.
- Rationale: Existing existence checks alone can mark corrupted assets as installed; probe closes this gap.
- Alternatives considered:
  - File existence only (rejected: false positives on corrupt files).
  - Full inference smoke test for every startup (rejected: too slow/heavy for startup gate).

## Decision 4: Install strategy is download-to-temp + verify + atomic move

- Decision: For each category, download to temp partial path, validate integrity (size/hash when available), then atomically promote to final path.
- Rationale: Existing LLM and TTS flows already use partial files and rename semantics; extending this pattern gives crash-safe installs.
- Alternatives considered:
  - Direct write to final destination (rejected: exposes half-installed state).
  - Non-atomic copy-over (rejected: vulnerable to interruption and race conditions).

## Decision 5: Version policy is repair-only, not forced startup upgrades

- Decision: If an installed model is valid and ready, keep it even when defaults manifest changes; re-provision only missing/invalid categories.
- Rationale: User-confirmed clarification and avoids surprise startup delays/network use.
- Alternatives considered:
  - Force re-provision on any manifest version mismatch (rejected by clarification).
  - Force only major-version upgrades (rejected as unnecessary complexity for this scope).

## Decision 6: Unified provisioning event stream on top of existing low-level events

- Decision: Add high-level `model-provisioning-state-changed` event payload with per-category phase/status/progress/error while preserving existing per-manager progress events.
- Rationale: Boot UI needs one coherent event for rendering 3-row blocking screen and retry state.
- Alternatives considered:
  - UI subscribes to three existing event families and derives state client-side (rejected: brittle and duplicates backend state machine logic).

## Decision 7: Keep debug dropdown UX unchanged and independent from provisioning gate

- Decision: Footer dropdowns remain debug-only (`settings.debug_mode`), while provisioning gate runs before main app for all builds.
- Rationale: Matches current behavior and avoids environment divergence while satisfying production constraints.
- Alternatives considered:
  - Skip provisioning in debug builds (rejected: increases dev/prod behavior drift and weakens self-healing validation).

## Decision 8: Persist minimal registry metadata separate from UI settings

- Decision: Store category install metadata (id/version/verified timestamp) under app data model registry, while selection settings remain in existing settings store.
- Rationale: Keeps readiness and install provenance explicit without overloading user-editable settings.
- Alternatives considered:
  - Derive everything from settings only (rejected: settings can reference absent files and lack verification fields).
  - Derive everything from filesystem scan only (rejected: cannot capture verification/version provenance).

## Decision 9: Retry semantics should restart failed category jobs while preserving ready categories

- Decision: Retry action re-runs provisioning only for categories not in Ready state, preserving completed categories and progress where possible.
- Rationale: Reduces wasted time and bandwidth and aligns with user expectation of targeted recovery.
- Alternatives considered:
  - Full restart of all category downloads on retry (rejected: inefficient and frustrating).

## Decision 10: Runtime disappearance handling remains non-blocking and restart-repair based

- Decision: If a model disappears during runtime, emit non-fatal warning and prompt repair on restart; do not hot-switch to provisioning screen in this feature.
- Rationale: Matches scoped requirement and avoids intrusive runtime transitions.
- Alternatives considered:
  - Immediate runtime hot-repair with UI takeover (rejected: out of current scope).

## Measured Outcomes (SC-001..SC-005)

Measurement scope for this implementation pass:

- Frontend regression run (2026-02-14): `bun run vitest run src/test src/components/footer/Footer.test.tsx src/components/llm-model-selector/__tests__/LlmModelSelector.test.tsx src/components/tts-model-selector/__tests__/TtsModelSelector.test.tsx`
- Result: 6 files passed, 12 tests passed.
- Backend command attempted: `cargo test --manifest-path src-tauri/Cargo.toml model_boot_tests`
- Backend status: compile passed after borrow-fix update; runtime test binary exited with `STATUS_ENTRYPOINT_NOT_FOUND` on Windows environment.

Outcome recording:

| Scenario                                     | Target | Observed (this run)                                                                                                                                  | Status                    |
| -------------------------------------------- | ------ | ---------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------- |
| SC-001 clean-install reaches ready           | >=95%  | Simulated path covered by `src/test/boot-gate.test.tsx` (1/1)                                                                                        | Baseline pass (simulated) |
| SC-002 ready-path bypass startup             | >=99%  | Covered by ready-state regression in `src/test/boot-gate.test.tsx` (1/1)                                                                             | Baseline pass (simulated) |
| SC-003 missing-category recovery             | 100%   | Covered by `src/test/boot-gate-repair.test.tsx` (1/1)                                                                                                | Baseline pass (simulated) |
| SC-004 transient failure then retry recovery | >=90%  | Covered by failure + retry regression in `src/test/boot-gate-failure.test.tsx` (1/1)                                                                 | Baseline pass (simulated) |
| SC-005 failed sessions show retry + details  | 100%   | Covered by failure details and retry regressions in `src/test/boot-gate-failure.test.tsx` and `src/test/boot-gate-metrics.test.tsx` (3/3 assertions) | Pass                      |

Follow-up for release-quality measurement:

- Run manual 10+ sample batches per scenario using `scripts/ci/provisioning-metrics.ps1` to replace simulated baseline counts with empirical rates.
- Resolve Windows backend runner entrypoint issue before final SC reporting that includes backend runtime coverage.
