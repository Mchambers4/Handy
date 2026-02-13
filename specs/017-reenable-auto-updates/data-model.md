# Data Model: Re-enable Custom Auto Updates

## Entities

### Update Source

Represents where clients read updater metadata and artifacts.

- **Fields**
  - `id` (string, e.g., `windows-stable`)
  - `base_url` (string, HTTPS)
  - `channel` (enum: `stable`)
  - `platform` (enum: `windows`)
  - `owner` (enum: `fork-maintainer`)
  - `read_access` (enum: `public`)
  - `write_actor` (enum: `ci-workflow`)

- **Validation Rules**
  - `base_url` MUST be HTTPS.
  - `channel` MUST be `stable` for this feature.
  - `platform` MUST be `windows` for this feature.
  - `owner` MUST be `fork-maintainer` for this feature.

### Build-Time Updater Config

Represents release-time updater values injected from fork CI into app config.

- **Fields**
  - `release_id` (string)
  - `endpoint_urls` (list<string>)
  - `public_key` (string)
  - `injected_by` (enum: `fork-ci`)
  - `sealed_at_build` (boolean)

- **Validation Rules**
  - `endpoint_urls` MUST be HTTPS URLs.
  - `public_key` MUST match active fork `Trust Key`.
  - `sealed_at_build` MUST be true.

### Trust Key

Represents the public key embedded in app updater configuration.

- **Fields**
  - `key_id` (string)
  - `public_key` (string, updater-compatible format)
  - `managed_by` (enum: `fork-ci-secret-store`)
  - `status` (enum: `active`, `rotating`, `revoked`)

- **Validation Rules**
  - `public_key` MUST be non-empty and parseable by updater verification.
  - Exactly one `active` key MAY exist for the Windows stable channel at a time.

### Signed Release Artifact

Represents a published Windows installer/update artifact.

- **Fields**
  - `version` (string, semver)
  - `platform` (enum: `windows`)
  - `arch` (enum: `x64`, `arm64`)
  - `artifact_url` (string)
  - `signature` (string)
  - `published_at` (datetime)
  - `verification_status` (enum: `pending`, `verified`, `rejected`)

- **Validation Rules**
  - `artifact_url` MUST resolve under the configured `Update Source`.
  - `signature` MUST validate against current active `Trust Key` before promotion.

### Update Metadata Record

Represents updater metadata consumed by clients (latest Windows stable release details).

- **Fields**
  - `channel` (enum: `stable`)
  - `platform` (enum: `windows`)
  - `version` (string)
  - `artifact_refs` (list of URLs)
  - `signature_refs` (list of signatures or signature files)
  - `generated_by` (enum: `ci-workflow`)
  - `published` (boolean)

- **Validation Rules**
  - MUST reference only artifacts that exist and are signed.
  - MUST be internally consistent for version/platform before publication.

### Cutover Notice

Represents operator/user communication state for manual reinstall migration.

- **Fields**
  - `cutover_version` (string)
  - `reinstall_required` (boolean = true)
  - `instructions_url` (string)
  - `support_owner` (string/team)
  - `window_start` (datetime)
  - `window_end` (datetime)

- **Validation Rules**
  - `reinstall_required` MUST be true for this feature.
  - `instructions_url` MUST be reachable before cutover announcement.

## Relationships

- `Update Source` (1) -> (many) `Signed Release Artifact`
- `Build-Time Updater Config` (1 per release) targets one `Update Source`
- `Build-Time Updater Config.public_key` references active `Trust Key`
- `Trust Key` (1 active) verifies (many) `Signed Release Artifact`
- `Update Metadata Record` references (many) `Signed Release Artifact`
- `Cutover Notice` points users to the `Update Source` bootstrap path and support process

## State Transitions

- **Trust Key**: `active` -> `rotating` -> `active` (new key) or `revoked`
- **Build-Time Updater Config**: draft CI variables -> injected during build -> immutable in shipped artifact
- **Signed Release Artifact**: `pending` -> `verified` -> published; invalid path: `pending` -> `rejected`
- **Update Metadata Record**: draft -> validated -> published
- **Client migration state**: pre-cutover install -> manual reinstall complete -> updater active on new trust/source
