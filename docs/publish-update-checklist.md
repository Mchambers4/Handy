# Publish Update Checklist (No-Rebuild First)

Use this checklist after a successful Release build to publish safely without triggering another expensive build.

## Goal

- Prefer publish-only and mirror-only actions.
- Rebuild only when artifacts are missing, invalid, or wrong version.

## Inputs

- Source repo release tag (example: v0.1.2)
- Public updates repo (example: ryanbourque/bp-notes-updates)

## Decision Gate (Do I need to rebuild?)

Do not rerun Release if all are true:

- Draft release exists for the target tag.
- Draft contains signed Windows assets (.exe/.msi and .sig).
- Draft contains latest.json.
- Version/tag is correct.

Rebuild is required only if any are true:

- Wrong version/tag was built.
- Signed artifacts are missing.
- latest.json is missing from source release artifacts.
- Build validation failed in the Release workflow.

## Publish-Only Flow (Preferred)

1. Open source/private repo Releases.
2. Open target draft release.
3. Click Publish release.
4. Confirm Publish Updater Artifacts workflow starts automatically.
5. Confirm workflow passes.

## Mirror-Only Recovery (No Rebuild)

Use this when Release already succeeded but mirror did not run or failed.

1. Open Actions -> Publish Updater Artifacts.
2. Run workflow manually with release_tag = target tag.
3. Wait for success.

CLI equivalent:

gh workflow run "Publish Updater Artifacts" -f release_tag=vX.Y.Z --ref main

## Public Repo Validation (Required)

For the same tag in public updates repo, verify:

- latest.json exists.
- Windows assets exist (.exe/.msi).
- Signature files exist (.sig).
- latest.json platform URLs point to public repo release/download path for that tag.

## Client Validation (Cost-Aware)

Use one low-cost smoke test from an installed previous version:

1. Launch installed app (not dev mode).
2. Trigger Check for updates.
3. Verify update discover -> download -> install -> relaunch.
4. Verify app reports target version after relaunch.

## Release-Day Exit Criteria

- Source release published.
- Mirror workflow succeeded.
- Public release payload validated.
- One client smoke test passed.
- Evidence links captured (Release run URL, mirror run URL, public release URL).

## Fast Triage

If Check for updates appears to do nothing:

- Confirm app is installed build, not bun run tauri dev.
- Confirm installed version is lower than published version.
- Confirm latest.json endpoint is reachable.
- Confirm latest.json version and URLs match expected public tag.
- If endpoint/key cutover changed, perform one-time manual reinstall to latest, then validate next version upgrade.