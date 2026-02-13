# Publish Update Tasks (Speckit Style)

Goal: publish a release that can be discovered and installed by existing app clients.

Scope: Windows stable updater flow using source/private repo + public updates repo mirror.

## 5-Check Build Gate (Stop/Go)

Run these checks before T004. If any check fails, stop and fix first.

- [ ] G001 Updater endpoint is correct
  - `FORK_UPDATER_ENDPOINTS` equals:
    - `https://github.com/<PUBLIC_UPDATES_REPO>/releases/latest/download/latest.json`
  - Pass when: value is exact and HTTPS.

- [ ] G002 Signing materials are present
  - `FORK_UPDATER_PUBKEY`
  - `TAURI_SIGNING_PRIVATE_KEY`
  - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
  - Pass when: all are non-empty in source/private repo settings.

- [ ] G003 Mirror auth/target are configured
  - `UPDATES_REPO_TOKEN` exists and has write access to `<PUBLIC_UPDATES_REPO>`.
  - `PUBLIC_UPDATES_REPO` is set to intended public repo.
  - Pass when: token and target repo are both valid.

- [ ] G004 Version/tag progression is valid
  - `src-tauri/tauri.conf.json` version is greater than installed baseline version.
  - Planned tag follows `vX.Y.Z` from that version.
  - Pass when: client-under-test has lower version (e.g., `0.1.2 -> 0.1.3`).

- [ ] G005 No-rebuild path is exhausted
  - Confirm this is not solvable by mirror-only rerun (`R001`) or publish-only action (`R002`).
  - Pass when: build is actually needed for new artifacts/version.

Build decision:

- GO: all G001-G005 checked.
- NO-GO: any unchecked item; do not run `Release` yet.

## Task Board

- [ ] T001 Verify required CI config exists
  - Repo: source/private repo (where `Release` workflow runs)
  - Required values:
    - `FORK_UPDATER_ENDPOINTS`
    - `FORK_UPDATER_PUBKEY`
    - `TAURI_SIGNING_PRIVATE_KEY`
    - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
    - `UPDATES_REPO_TOKEN`
    - `PUBLIC_UPDATES_REPO`
  - Done when: all values are present and non-empty.

- [ ] T002 Set updater endpoint to public `latest.json`
  - Set `FORK_UPDATER_ENDPOINTS` to:
    - `https://github.com/<PUBLIC_UPDATES_REPO>/releases/latest/download/latest.json`
  - Done when: endpoint opens in browser (may 404 before first mirror, that is acceptable).

- [ ] T003 Prepare release version/tag
  - Update `src-tauri/tauri.conf.json` `version` to next release.
  - Commit and push to release branch (`main` unless otherwise used).
  - Done when: GitHub source branch contains target version.

- [ ] T004 Run Release workflow (expensive build)
  - Actions -> `Release` -> `Run workflow`.
  - Wait for all jobs to pass.
  - Done when: draft release `vX.Y.Z` exists with Windows signed assets and `latest.json`.

- [ ] T005 Publish source release (no rebuild)
  - Open draft release in source/private repo.
  - Click `Publish release`.
  - Done when: source release is public/published and tag is final.

- [ ] T006 Verify mirror workflow execution
  - Check Actions -> `Publish Updater Artifacts`.
  - If auto-trigger did not run or failed, run manually with `release_tag=vX.Y.Z`.
  - Done when: mirror workflow status is green for target tag.

- [ ] T007 Verify mirrored payload in public updates repo
  - Open public repo release `vX.Y.Z`.
  - Confirm files exist:
    - `latest.json`
    - `.exe` and/or `.msi`
    - `.sig` files
  - Done when: all required files are present in public release.

- [ ] T008 Verify `latest.json` content
  - Open `latest.json` from public release.
  - Confirm:
    - `version` equals `X.Y.Z`
    - each platform URL points to `https://github.com/<PUBLIC_UPDATES_REPO>/releases/download/vX.Y.Z/...`
    - signatures are populated
  - Done when: metadata points only to public repo assets for the target tag.

- [ ] T009 Run client update smoke test
  - Use installed app build (not `bun run tauri dev`).
  - Start from previous installed version (`X.Y.(Z-1)`), then click `Check for updates`.
  - Done when: app discovers update, downloads, installs, relaunches, and shows `X.Y.Z`.

- [ ] T010 Record release evidence
  - Save links:
    - source `Release` workflow run
    - `Publish Updater Artifacts` workflow run
    - public release URL
    - smoke test proof (screenshot/log)
  - Done when: evidence is stored with release notes/runbook.

## No-Rebuild Decision Rules

- Do NOT rerun `Release` if T004 already succeeded and source draft contains valid assets + `latest.json`.
- Do rerun only when one of these is true:
  - wrong version/tag was built
  - source release missing signed artifacts
  - source release missing `latest.json`
  - Release workflow failed build/sign/metadata validation

## Recovery Tasks (No Rebuild)

- [ ] R001 Mirror rerun only
  - Run `Publish Updater Artifacts` manually for existing `vX.Y.Z`.
  - Use when: source release is correct but public repo payload is missing/stale.

- [ ] R002 Re-publish source release only
  - If release remained draft, publish it.
  - Use when: build completed but mirror never triggered because release was not published.

- [ ] R003 Endpoint/config fix only
  - Fix `PUBLIC_UPDATES_REPO` / `UPDATES_REPO_TOKEN` / endpoint var.
  - Rerun mirror workflow for same tag.
  - Use when: mirror job failed due to auth or target repo config.

## Operator Command Snippets

- Manual mirror run:
  - `gh workflow run "Publish Updater Artifacts" -f release_tag=vX.Y.Z --ref main`

- Open public metadata URL:
  - `https://github.com/<PUBLIC_UPDATES_REPO>/releases/latest/download/latest.json`
