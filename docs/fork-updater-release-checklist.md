# Fork Updater Release Checklist (Windows Stable)

## Preflight

- [ ] `FORK_UPDATER_ENDPOINTS` configured (HTTPS URLs)
- [ ] `FORK_UPDATER_PUBKEY` configured
- [ ] `PUBLIC_UPDATES_REPO` configured (default `ryanbourque/bp-notes-updates`)
- [ ] Signing secrets present (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`)
- [ ] `UPDATES_REPO_TOKEN` present (write access to public updates repo)
- [ ] Release maintainers/approvers available

## Build/Publish

- [ ] Release workflow triggered
- [ ] Updater injection step passed
- [ ] Updater validation step passed
- [ ] Metadata validation step passed
- [ ] Signed Windows artifacts uploaded
- [ ] `latest.json` published for stable channel
- [ ] Windows entries in `latest.json` point to signed `.exe` installer (not `.msi`)

## Client Verification

- [ ] Post-cutover client discovers update in <=60 seconds
- [ ] Client installs update and relaunches with target version
- [ ] Invalid signature test rejected
- [ ] Endpoint outage behavior verified (non-destructive failure)

## Post-Release

- [ ] Evidence recorded (workflow URL, screenshots/logs, outcomes)
- [ ] Announcement posted
- [ ] Support contact path confirmed
