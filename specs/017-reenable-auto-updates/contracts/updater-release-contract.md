# Contract: Windows Stable Updater Release

## Scope

This contract defines configuration and operational interfaces required to publish and validate Windows stable updates on the fork-managed updater path.

## Operational Ownership Contract

- Canonical operational procedure: `docs/fork-updater-runbook.md`
- Canonical release evidence checklist: `docs/fork-updater-release-checklist.md`
- Canonical incident record template: `docs/fork-updater-incident-template.md`
- Release maintainers MUST keep these documents current with workflow/config changes.

## Configuration Contract

### Updater Configuration (`src-tauri/tauri.conf.json`)

- `plugins.updater.endpoints`
  - **Type**: string[]
  - **Requirement**: MUST contain fork-owned public HTTPS endpoint(s) for Windows stable metadata.
- `plugins.updater.pubkey`
  - **Type**: string
  - **Requirement**: MUST match active fork trust key used by CI signing workflow.

### Build/Release Injection Contract

- Updater endpoint URL(s) and updater public key MUST be sourced from fork CI variables/secrets at build/release time.
- Built client artifacts MUST contain fixed updater endpoint/key values.
- Runtime user-editable endpoint/key configuration MUST NOT be required or exposed for this feature.

### Runtime Behavior (`src-tauri/src/lib.rs` + settings)

- `tauri_plugin_updater` plugin MUST be registered.
- `trigger_update_check` command MUST emit `check-for-updates` only when `update_checks_enabled` is true.

## Release Publication Contract

### Inputs

- Version from `src-tauri/tauri.conf.json`
- Signed Windows artifacts (x64 and/or arm64)
- CI-managed signing credentials and permissions

### Required Outputs

- Published signed Windows artifacts in public HTTPS location
- Published latest updater metadata for `stable/windows`
- Verification evidence record (artifact signature verification + client update check proof)

### Publication Rules

1. Only approved CI workflows may publish/update metadata and artifacts.
2. Metadata MUST reference existing signed artifacts only.
3. Release promotion MUST be blocked if signature verification fails.
4. Release promotion MUST be blocked if metadata validation fails.
5. Release announcement MUST be blocked until checklist evidence is completed.

## Verification Contract

### Success Path Criteria

1. A post-cutover Windows client discovers update within 60 seconds.
2. Update installs and relaunches to target version.
3. Signature validates against configured public key.

### Failure Path Criteria

1. Invalid signature -> install blocked, app unchanged.
2. Endpoint unavailable -> update check fails gracefully, app remains usable.
3. Malformed metadata -> publication blocked or rollback invoked before announcement.

## Cutover Contract

- Pre-cutover users MUST follow manual reinstall instructions once.
- Post-reinstall builds MUST use fork-managed endpoint and trust key for all future automatic updates.
- Cutover notice MUST include support owner/contact and rollback communication path.
- Any updater incident MUST be captured via `docs/fork-updater-incident-template.md`.
