# Data Model — BP Notes Onboarding Model Bundle Install

## 1) ModelBundleMetadata

Metadata returned by authenticated package-metadata lookup for model installation.

Fields:

- `url` (string, required; time-limited package URL)
- `version` (string, required; authoritative install version)
- `filename` (string, optional; defaults to `models.zip` when absent)

Validation rules:

- `url` must be non-empty and parseable.
- `version` must be non-empty.
- URL is session-scoped and must not be persisted beyond active install attempt.

---

## 2) ModelBundleInstallAttempt

Represents one end-to-end onboarding install execution.

Fields:

- `correlation_id` (string, required)
- `requested_version_hint` (string, optional)
- `resolved_version` (string, required)
- `state` (enum, required)
  - `idle | requesting_url | downloading | extracting | validating | success | error`
- `phase_retry_counts` (object, required)
  - `downloading` (integer >= 0)
  - `extracting` (integer >= 0)
  - `validating` (integer >= 0)
- `retry_budget_per_phase` (integer, required; bounded)
- `started_at` (timestamp, required)
- `finished_at` (timestamp, optional)
- `error` (InstallErrorSignal, optional)

State transitions:

- `idle -> requesting_url -> downloading -> extracting -> validating -> success`
- `requesting_url|downloading|extracting|validating -> error`
- `error -> same_phase` (retry if retry budget remains)
- `error -> requesting_url` (re-download restart)

Rules:

- Once retry budget for a phase is exhausted, same-phase retry is disallowed and explicit re-download restart is required.

---

## 3) DownloadArtifact

Represents on-disk bundle package used for extraction.

Fields:

- `path` (string, required)
- `filename` (string, required)
- `downloaded_bytes` (integer, required)
- `total_bytes` (integer, optional)
- `checksum` (string, optional)
- `is_complete` (boolean, required)

Validation rules:

- Partial/failed downloads must be cleaned up.
- Successful extraction+validation triggers delete attempt.
- Delete failure after success is non-fatal and recorded diagnostically.

---

## 4) InstalledModelFolders

Validated destination folders in app-data root.

Fields:

- `app_data_dir` (string, required)
- `models_dir` (string, required)
- `tts_models_dir` (string, required)
- `llm_models_dir` (string, required)

Validation rules:

- All three directories must exist post-extract.
- Each directory must contain at least one file.
- Extraction overwrite policy: matching paths replaced; non-conflicting existing files preserved.

---

## 5) InstallProgressSignal

Structured progress payload emitted to frontend/event stream.

Fields:

- `correlation_id` (string, required)
- `phase` (enum, required: `download | extract`)
- `downloadedBytes` (integer, optional)
- `totalBytes` (integer, optional)
- `percent` (number, optional)
- `speedBps` (number, optional)
- `etaSeconds` (number, optional)
- `currentFile` (string, optional)
- `extractedCount` (integer, optional)
- `totalCount` (integer, optional)

Rules:

- Download signals should include byte counters when available.
- Extract signals are best-effort and may omit totals.

---

## 6) InstallErrorSignal

Structured terminal/non-terminal failure payload.

Fields:

- `correlation_id` (string, required)
- `phase` (enum, required: `requesting_url | downloading | extracting | validating | cleanup`)
- `errorCode` (string, required)
- `message` (string, required)
- `details` (object, optional)
- `retryable` (boolean, required)

Rules:

- API keys must never appear in `message` or `details`.
- Auth failures map to key-step recovery action.
- Cleanup-phase errors after successful validation are diagnostics-only and not user-fatal.

---

## 7) ModelBundleInstalledSignal

Structured success payload emitted after validation (and delete attempt).

Fields:

- `correlation_id` (string, required)
- `version` (string, required; resolved authoritative version)
- `appDataDir` (string, required)
- `folders` (object, required)
  - `models` (string)
  - `tts_models` (string)
  - `llm_models` (string)
- `cleanupDeleted` (boolean, optional)

Rules:

- Success payload is emitted only after extraction and folder validation succeed.
- `cleanupDeleted=false` is allowed while still reporting success.
