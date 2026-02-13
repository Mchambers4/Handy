# Fork Updater Runbook (Windows Stable)

## Scope

This runbook covers fork-owned updater releases for Windows stable channel, including cutover, recurring releases, rollback, and key-rotation response.

## Ownership

- Endpoint ownership: fork maintainer
- Signing trust chain ownership: fork maintainer
- Release publication actor: approved CI workflows only
- Human approver: fork release maintainers

## Required CI Configuration

Set these in repository/environment variables or secrets:

- `FORK_UPDATER_ENDPOINTS` (comma-separated HTTPS URLs)
- `FORK_UPDATER_PUBKEY` (updater public key)
- `PUBLIC_UPDATES_REPO` (public repo for updater artifacts, default `ryanbourque/bp-notes-updates`)
- `TAURI_SIGNING_PRIVATE_KEY`
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
- `UPDATES_REPO_TOKEN` (PAT with Contents: Read/Write on public updates repo)

## First Cutover (Manual Reinstall Bootstrap)

1. Confirm endpoint hosts updater metadata/artifacts over HTTPS.
   - Recommended endpoint: `https://github.com/ryanbourque/bp-notes-updates/releases/latest/download/latest.json`
2. Confirm signing keypair is provisioned and CI secrets are populated.
3. Trigger release workflow and ensure updater injection/validation steps pass.
4. Confirm Windows updater metadata (`latest.json`) is generated and valid.
5. Publish user-facing reinstall instructions and support contact path.
6. Announce cutover window; require one-time reinstall for pre-cutover installs.
7. Validate post-reinstall clients discover and install updates.

## Recurring Stable Release

1. Bump version in `src-tauri/tauri.conf.json`.
2. Run release workflow.
3. Validate build workflow checks:
   - updater env fail-fast
   - updater config injection/validation
   - metadata validation
4. Validate update discovery/install from a post-cutover Windows client.
5. Record evidence in release checklist before announcement.

## Rollback Procedures

### Endpoint outage

1. Pause release announcement.
2. Restore endpoint availability or switch to validated standby URL.
3. Re-run metadata validation and client checks.
4. Resume announcement only after verification evidence is updated.

### Malformed metadata

1. Unpublish or replace malformed metadata.
2. Re-run metadata validation in CI.
3. Re-test client discovery/install.
4. Re-announce only after checks pass.

### Invalid signature artifacts

1. Block release promotion immediately.
2. Rebuild and re-sign artifacts via CI.
3. Re-validate signature acceptance on client.

## Signing Key Compromise / Rotation Playbook

1. Treat compromise as incident; halt release promotion.
2. Rotate signing key material in CI secret store.
3. Update `FORK_UPDATER_PUBKEY` for subsequent builds.
4. Rebuild release with new key and publish fresh metadata.
5. Verify clients accept only newly signed artifacts.
6. Record incident actions in updater incident template.

## Verification Evidence Requirements

Capture and store:

- Workflow run URL
- Version released
- Endpoint URL used
- Metadata validation result
- Success-path client update proof
- Failure-path drill result (invalid signature or endpoint outage)
