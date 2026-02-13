# Quickstart: Re-enable Custom Auto Updates (Windows Stable)

## Prerequisites

- Access to repository and GitHub Actions release workflow permissions.
- CI secrets configured for updater signing (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) and required signing credentials already used in build workflow.
- Fork-owned public HTTPS hosting location ready for updater metadata/artifacts.
- Fork CI variables/secrets defined for updater endpoint URL(s) and updater public key injection at build/release time.
- A Windows test machine with a pre-cutover install and a second machine/VM for clean-install validation.
- Canonical runbook and checklist available:
  - `docs/fork-updater-runbook.md`
  - `docs/fork-updater-release-checklist.md`
  - `docs/fork-updater-incident-template.md`

## First Cutover Release (Bootstrap)

1. Set fork updater endpoint URL(s) and updater public key in fork CI variables/secrets used at build/release time.
2. Ensure release workflow injects those values into updater config in `src-tauri/tauri.conf.json` (or generated equivalent) before packaging.
3. Verify updater plugin remains enabled in `src-tauri/src/lib.rs` and capability includes updater usage (`src-tauri/capabilities/desktop.json`).
4. Ensure release workflow references fork CI-managed signing credentials and no manual local signing step is required.
5. Build and publish draft Windows release through `.github/workflows/release.yml`.
6. Validate release artifacts/signatures and published updater metadata in fork hosting endpoint.
7. Publish user-facing reinstall instructions and support contact path.
8. Announce cutover window and require one-time reinstall for pre-cutover users.
9. Record verification evidence using `docs/fork-updater-release-checklist.md`.

## Recurring Stable Release Flow

1. Bump app version in `src-tauri/tauri.conf.json`.
2. Trigger release workflow.
3. Confirm signed Windows artifacts uploaded and updater metadata updated.
4. Validate update discovery from an installed post-cutover build.
5. Record verification evidence before announcing release availability.

## Validation Checklist

1. On a post-cutover Windows install, trigger update check and confirm new version discovery within 60s.
2. Install update and confirm app relaunches on target version.
3. Test invalid-signature artifact path and confirm update install is rejected.
4. Test endpoint unavailable path and confirm app remains usable without destructive effects.
5. Confirm update checks respect `update_checks_enabled` setting.

## Rollback / Incident Drill

1. If malformed metadata is published, unpublish/replace metadata and re-run validation before re-announcement.
2. If signing compromise is suspected, rotate CI-managed signing key material and publish new trusted metadata/artifacts.
3. If endpoint outage occurs, post status update and defer release announcement until checks pass.
4. Record incident details and actions in `docs/fork-updater-incident-template.md`.

## Validation Record

- [ ] Quickstart executed end-to-end on Windows test environment.
- [ ] Build-time updater injection and validation steps passed in CI.
- [ ] Release evidence captured in `docs/fork-updater-release-checklist.md`.
- [ ] Failure drill evidence captured for at least one scenario (invalid signature or endpoint outage).
