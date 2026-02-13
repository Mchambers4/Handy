# Updater CI Scripts

This directory contains CI helper scripts used to configure and validate fork-specific updater settings at build/release time.

## Scripts

- `inject-updater-config.ps1`: injects updater endpoint URL(s) and updater public key into `src-tauri/tauri.conf.json` from environment variables.
- `validate-updater-config.ps1`: validates updater configuration requirements (HTTPS endpoint(s), non-empty key, placeholder checks).

## Expected Environment Variables

- `FORK_UPDATER_ENDPOINTS`: one or more endpoint URLs, separated by commas.
- `FORK_UPDATER_PUBKEY`: updater public key value.

## Usage in CI

1. Run `inject-updater-config.ps1` before packaging.
2. Run `validate-updater-config.ps1` after injection.
3. Fail the build if validation fails.
