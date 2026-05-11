# Fork Updater Runbook (Windows Stable)

## Scope

This runbook covers fork-owned updater releases for Windows stable channel, including cutover, recurring releases, rollback, and key-rotation response.

For a release-day, no-rebuild-first checklist, see `docs/publish-update-checklist.md`.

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

## Release Operator SOP

Use this procedure for each stable Windows release.

### A. Preflight (must pass)

1. Confirm release branch/head is pushed and version bump is merged.
2. Confirm required CI values exist in source/private repo:
   - `FORK_UPDATER_ENDPOINTS`
   - `FORK_UPDATER_PUBKEY`
   - `TAURI_SIGNING_PRIVATE_KEY`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
   - `UPDATES_REPO_TOKEN`
   - `PUBLIC_UPDATES_REPO`
3. Confirm public updates repo is reachable and writable.

### B. Build + Draft Release

1. Trigger `Release` workflow (GitHub Actions UI).
2. Wait for `create-release` and Windows `build` jobs to pass.
3. Verify draft release exists with expected tag (`vX.Y.Z`) and signed Windows assets.

Optional CLI trigger:

```bash
gh workflow run "Release" --ref main
```

### C. Publish + Mirror Updater Artifacts

1. Publish the draft release in source/private repo.
2. Confirm `Publish Updater Artifacts` starts automatically (`release.published` trigger).
3. Verify mirror workflow succeeds and uploads to public updates repo.

Manual fallback (if trigger did not run):

```bash
gh workflow run "Publish Updater Artifacts" -f release_tag=vX.Y.Z --ref main
```

### D. Validate Public Updater Payload

1. Open public repo release for `vX.Y.Z`.
2. Confirm release contains:
   - `latest.json`
   - Windows installer asset(s) (`.exe`, `.msi`)
   - Signature files (`.sig`)
3. Open `latest.json` and verify each platform URL points to:
   - `https://github.com/<PUBLIC_UPDATES_REPO>/releases/download/vX.Y.Z/...`
4. For Windows platform entries, verify URL ends with `.exe` and signature matches the `.exe.sig` content.

### E. Client Smoke Test (required)

1. Install previous app version on a Windows machine.
2. Trigger update check in-app.
3. Confirm download, install, relaunch, and target version.
4. Run one negative-path check (invalid signature or endpoint outage) and confirm safe failure.

### F. Evidence + Closeout

Record:

- Source `Release` workflow URL
- `Publish Updater Artifacts` workflow URL
- Public release URL
- Smoke test outcome (success/failure)
- Negative-path test outcome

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
