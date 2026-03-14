# Phase 0 Research — BP Notes Onboarding Model Bundle Install

## Decision 1: Use one authenticated metadata lookup followed by one bundle download

- Decision: Resolve one package URL/version from the existing authenticated metadata service and perform a single `models.zip` transfer per install attempt.
- Rationale: Simplifies onboarding UX and aligns with package-bundle delivery intent.
- Alternatives considered:
  - Keep three separate model downloads (rejected: higher failure surface and UX complexity).
  - Multi-bundle download by category (rejected: out of scope and no user benefit for this release).

## Decision 2: Extract directly into app-data root with strict containment checks

- Decision: Extract archive entries into app-data root so `models/`, `tts_models/`, and `llm_models/` become siblings.
- Rationale: Matches expected runtime discovery paths and avoids extra post-processing moves.
- Alternatives considered:
  - Extract to staging directory and move folders later (rejected: additional complexity and failure points).
  - Extract under nested subfolder (rejected: breaks expected folder discovery).

## Decision 3: Enforce ZipSlip prevention by canonical path verification

- Decision: Reject archive entries with absolute paths, parent traversal, or canonicalized destinations outside app-data root.
- Rationale: Mandatory security control for untrusted archive contents.
- Alternatives considered:
  - Naive join-only extraction (rejected: path traversal risk).
  - Allowlist filenames only (rejected: brittle and incompatible with evolving bundle content).

## Decision 4: Deterministic overwrite policy uses in-place replacement

- Decision: Overwrite files at matching paths and preserve non-conflicting pre-existing files.
- Rationale: Deterministic outcomes without destructive folder wipes.
- Alternatives considered:
  - Pre-clean entire folders (rejected: higher risk of unintended data loss).
  - Fail on existing files (rejected: poor upgrade/recovery experience).

## Decision 5: Server-returned version is authoritative

- Decision: Install and report the version provided by metadata response, even if it differs from a client hint.
- Rationale: Keeps release control on server side and avoids mismatch deadlocks.
- Alternatives considered:
  - Strict client/server version match required (rejected: fragile during rollout transitions).
  - Retry until requested version appears (rejected: unnecessary delays and added complexity).

## Decision 6: Cleanup deletion failure is non-blocking for users

- Decision: Attempt zip deletion after successful extraction/validation; if deletion fails, keep onboarding success and record diagnostics only.
- Rationale: Installed models are usable; blocking on cleanup creates avoidable user friction.
- Alternatives considered:
  - Hard fail onboarding on cleanup failure (rejected: poor UX for low-impact lock conditions).
  - Silent ignore without diagnostics (rejected: weak operability).

## Decision 7: Bounded retries per phase

- Decision: Apply bounded retry budget per phase (`downloading`, `extracting`, `validating`), then require explicit re-download restart.
- Rationale: Deterministic support behavior and testability, avoids infinite loops.
- Alternatives considered:
  - Unlimited retries (rejected: non-deterministic behavior and confusing recovery).
  - No retry support (rejected: too brittle for transient failures).

## Decision 8: Emit structured phase diagnostics for field triage

- Decision: Emit progress, completion, and error signals with phase and correlation metadata for install attempts.
- Rationale: Enables debugging of field installs and aligns with acceptance criteria.
- Alternatives considered:
  - Ad-hoc string logs only (rejected: difficult to parse and correlate).
  - Success-only telemetry (rejected: insufficient for failure analysis).
