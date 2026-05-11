# Quickstart — BP Notes Onboarding Model Bundle Install

## Prerequisites

- Install dependencies: `bun install`
- Feature branch: `024-model-bundle-onboarding`
- Development model dependencies configured as required by repo docs

## 1) Run app and start onboarding

1. Run: `bun run tauri dev`
2. Launch onboarding and complete API key entry with valid credentials.

Expected:

- Onboarding transitions into model setup using a single bundle flow.

## 2) Validate download phase UX

1. Observe “Downloading models…” step.
2. Confirm progress updates show downloaded bytes and percent when total bytes is available.

Expected:

- One bundle download is shown (not three separate model categories).
- Retry action appears for network failures.

## 3) Validate extract/prepare phase UX

1. After download completion, observe “Preparing models…” step.
2. Confirm extract progress is emitted and phase transitions to validation.

Expected:

- Extraction targets app-data root.
- Required folders are validated before success.

## 4) Validate install output paths

After successful onboarding, verify app-data root contains:

- `models/`
- `tts_models/`
- `llm_models/`

Expected:

- All folders exist as top-level siblings in app-data root.
- Each folder is non-empty.

## 5) Validate failure and recovery behavior

### Auth failure

- Simulate metadata request unauthorized response.
- Expected: key-invalid/expired guidance + action to return to key step.

### Download interruption

- Simulate network error mid-download.
- Expected: partial artifact cleanup + retry support.

### Extraction failure

- Simulate corrupt or unsafe archive entry.
- Expected: extraction error with retry extraction or re-download options.

### Retry exhaustion

- Force repeated failures beyond per-phase retry budget.
- Expected: same-phase retry disabled and explicit re-download restart required.

## 6) Validate diagnostics

Inspect backend events/log output for one success and one failure path.

Expected signals:

- `download-progress` with `phase=download`
- `download-progress` with `phase=extract`
- `model-bundle-installed` with version and folder paths
- `model-bundle-error` with phase/error code/message

Security expectations:

- API key is never logged.
- SAS URL is not persisted beyond active attempt.
- ZipSlip payloads are rejected.

## Suggested Verification Commands

- Backend focused tests: `cargo test --manifest-path src-tauri/Cargo.toml --test model_bundle_extract --test model_bundle_security --test model_bundle_download`
- Frontend tests: `bun run test -- onboarding`
- Lint/typecheck: `bun run lint` and `bunx tsc --noEmit`

## Validation Outcomes (Current Implementation)

- ✅ Single install command + onboarding flow wiring completed (`install_model_bundle` + `OnboardingFlow`)
- ✅ Download/extract/install/error events are wired end-to-end with correlation-aware frontend listener handling
- ✅ ZipSlip rejection, extraction success, metadata success, failure classification, and retry-budget tests are added
- ✅ UI includes phase-aware error messaging plus retry/re-download/back-to-key actions
- ℹ️ Full command execution validation was deferred in this pass to honor non-blocking execution constraints
