# Data Model — First-Run Model Provisioning Gate

## 1) ProvisioningManifest

Represents versioned defaults source-of-truth for required categories.

Fields:

- `manifest_version` (string, required): Version identifier for defaults bundle.
- `updated_at` (datetime/string, required): Build-time timestamp for traceability.
- `categories` (array<ManifestCategoryEntry>, required, exactly 3 for this feature).

Validation rules:

- Must include one entry each for `stt`, `llm`, `tts`.
- `model_id`, `version`, and `install_subdir` must be non-empty.
- `url` host must be allowlisted.
- `bytes`/`sha256` are optional but must match if provided.

Relationships:

- One `ProvisioningManifest` has many `ManifestCategoryEntry`.

---

## 2) ManifestCategoryEntry

Describes one category’s deterministic default artifact and validation metadata.

Fields:

- `category` (enum: `stt | llm | tts`, required)
- `model_id` (string, required)
- `version` (string, required)
- `url` (string, required)
- `sha256` (string, optional)
- `bytes` (u64, optional)
- `install_subdir` (string, required)
- `entrypoint` (string, required)
- `probe_kind` (enum: `file_check | engine_open | command_probe`, required)

Validation rules:

- `entrypoint` must resolve under installed category directory.
- `category+model_id+version` must be unique in manifest.

Relationships:

- Belongs to `ProvisioningManifest`.
- Used by `CategoryInstallRecord` and `CategoryProvisioningState`.

---

## 3) CategoryInstallRecord

Persisted registry record describing currently installed and verified default for a category.

Fields:

- `category` (enum, required)
- `installed_model_id` (string, required)
- `installed_version` (string, required)
- `install_path` (string, required)
- `installed_at` (datetime/string, required)
- `verified_at` (datetime/string, optional)
- `sha256_verified` (bool, required)
- `probe_verified` (bool, required)
- `last_error` (string, optional)

Validation rules:

- One active record per category.
- A record is `ready` only when `probe_verified == true` and required files exist.

Relationships:

- One record per required category.
- Derived from `ManifestCategoryEntry` + successful provisioning run.

---

## 4) CategoryProvisioningState

Runtime state machine for one category during a provisioning session.

Fields:

- `category` (enum, required)
- `status` (enum: `queued | downloading | installing | verifying | ready | failed`, required)
- `progress_percent` (f64 0..100, optional)
- `downloaded_bytes` (u64, optional)
- `total_bytes` (u64, optional)
- `error_code` (string, optional)
- `error_message` (string, optional)
- `updated_at` (datetime/string, required)

Validation rules:

- `progress_percent` required when `status == downloading` and total known.
- `error_message` required when `status == failed`.

State transitions:

- `queued -> downloading`
- `downloading -> installing`
- `installing -> verifying`
- `verifying -> ready`
- `downloading|installing|verifying -> failed`
- `failed -> queued` (retry)

Relationships:

- Belongs to a single `ProvisioningSession`.

---

## 5) ProvisioningSession

Represents one startup-gated provisioning run across all categories.

Fields:

- `session_id` (string/uuid, required)
- `started_at` (datetime/string, required)
- `completed_at` (datetime/string, optional)
- `overall_status` (enum: `checking | provisioning | ready | error`, required)
- `categories` (array<CategoryProvisioningState>, required)
- `requires_provisioning` (bool, required)

Validation rules:

- `overall_status=ready` only when all category states are `ready`.
- `overall_status=error` when any category is `failed` and no in-flight recovery.

Relationships:

- Contains exactly 3 `CategoryProvisioningState` entries for this feature.

---

## 6) BootReadinessSnapshot

Read-only startup snapshot returned to frontend before provisioning starts.

Fields:

- `requires_provisioning` (bool, required)
- `categories_ready` (map category->bool, required)
- `missing_or_invalid_categories` (array<category>, required)
- `active_session_id` (string, optional)

Validation rules:

- If `requires_provisioning=false`, all category flags must be `true`.

Relationships:

- Inputs `ProvisioningSession` initialization.
