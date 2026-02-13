# Implementation Plan: Re-enable Custom Auto Updates

**Branch**: `017-reenable-auto-updates` | **Date**: February 12, 2026 | **Spec**: [specs/017-reenable-auto-updates/spec.md](specs/017-reenable-auto-updates/spec.md)
**Input**: Feature specification from `/specs/017-reenable-auto-updates/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Re-enable built-in updater behavior for the fork using the same updater pattern as Handy but with fork-controlled infrastructure: fork-owned public HTTPS endpoint, fork-owned signing trust chain, and CI-managed release signing. The implementation preserves existing update UX, enforces Windows-stable-only scope, and applies build/release-time injection of updater endpoint and public key from fork CI configuration.

## Technical Context

**Language/Version**: Rust (stable), TypeScript/React, YAML GitHub Actions workflows  
**Primary Dependencies**: Tauri v2, `tauri-plugin-updater`, GitHub Actions, `tauri-apps/tauri-action`  
**Storage**: Tauri settings store + fork-hosted HTTPS updater metadata/artifacts  
**Testing**: `cargo check`, `bun run build`, Windows manual updater validation (success/failure paths)  
**Target Platform**: Windows desktop clients (x64 + ARM64 builds from current release matrix)  
**Project Type**: Single-repo desktop app (Tauri backend + React frontend)  
**Performance Goals**: 95% of eligible Windows clients discover published update within 60 seconds  
**Constraints**: Stable channel only; hard cutover manual reinstall; runtime endpoint/key editing out of scope; endpoint/key injected at build/release from fork CI variables/secrets  
**Scale/Scope**: One fork release pipeline and one fork-managed stable updater path for Windows

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

No enforceable constitution rules exist in `.specify/memory/constitution.md` (placeholder template only). Gate status: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/017-reenable-auto-updates/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── components/settings/
└── hooks/

src-tauri/
├── tauri.conf.json
├── capabilities/desktop.json
└── src/
    ├── lib.rs
    └── settings.rs

.github/workflows/
├── build.yml
└── release.yml

docs/
└── (fork release/cutover runbook additions)
```

**Structure Decision**: Keep existing repo structure. Touch updater config/runtime in `src-tauri`, release/signing workflow behavior in `.github/workflows`, and operational how-to docs in feature artifacts (plus optional project docs additions).

## Phase 0: Research

- Validate best practices for fork-owned updater hosting with public read + CI-restricted write.
- Validate CI-managed signing/private key handling for updater trust chain in fork releases.
- Validate build-time endpoint/public-key injection patterns for Tauri config in release pipelines.
- Validate hard cutover/manual reinstall operator path for migrating existing installs.

## Phase 1: Design & Contracts

- Define domain entities for fork update source, trust key, build-time updater config, signed artifacts, and cutover notice.
- Define configuration/publication/verification contracts for Windows stable releases.
- Define quickstart runbook for first fork cutover release and recurring releases.
- Map integration points for `tauri.conf.json`, updater plugin usage, settings behavior, and release workflow secrets/variables.

## Constitution Check (Post-Design)

No enforceable constitution rules exist in `.specify/memory/constitution.md` (placeholder template only). Post-design status: PASS.

## Phase 2: Planning

- Create tasks for updater source/trust reconfiguration, CI signing/release setup, and cutover runbook execution.
- Include mandatory validation tasks for successful update, invalid signature rejection, and endpoint outage handling on Windows.

## Complexity Tracking

No constitution violations or complexity exemptions required.
