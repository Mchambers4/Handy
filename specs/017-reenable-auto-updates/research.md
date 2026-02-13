# Research: Re-enable Custom Auto Updates

## Decision 1: Fork-owned public HTTPS updater endpoint

- **Decision**: Host updater metadata and artifacts on a fork-owned public HTTPS endpoint with write access restricted to fork CI release workflows.
- **Rationale**: Keeps updater checks non-interactive for desktop clients while ensuring endpoint ownership and publication control remain with the fork maintainer.
- **Alternatives considered**: Using Handy-managed endpoint (rejected: wrong ownership and release control); authenticated client endpoint (rejected: adds update-check complexity and failure modes).

## Decision 2: Fork-owned CI-managed signing trust chain

- **Decision**: Use fork-managed signing key material in protected CI secrets/key vault and sign releases only in approved CI workflows.
- **Rationale**: Preserves trust-chain security, auditability, and repeatability while avoiding workstation key sprawl.
- **Alternatives considered**: Local-only maintainer signing (rejected for operational and security risk); split root/intermediate model (rejected for this phase due to setup overhead).

## Decision 3: Build/release-time updater config injection

- **Decision**: Inject updater endpoint URL(s) and public key during build/release from fork CI variables/secrets; ship those values as fixed application config.
- **Rationale**: Prevents runtime tampering and keeps fork-specific updater routing deterministic per release.
- **Alternatives considered**: Runtime-editable endpoint/key in settings (rejected by scope and security posture); partially runtime-switchable endpoints (rejected as unnecessary complexity for cutover).

## Decision 4: Hard cutover with manual reinstall bootstrap

- **Decision**: Require one-time manual reinstall for pre-cutover installs, then continue automatic updates on the fork trust/source path.
- **Rationale**: Simplifies trust migration and reduces ambiguous upgrade paths across legacy installs.
- **Alternatives considered**: In-place dual trust migration (rejected due to increased complexity/risk); running parallel old/new paths (rejected due to prolonged legacy exposure).

## Decision 5: Windows stable-only rollout

- **Decision**: Scope this feature to Windows `stable` channel only; defer macOS/Linux migration.
- **Rationale**: Minimizes blast radius and focuses release/process hardening on one platform.
- **Alternatives considered**: All-platform rollout in same feature (rejected due to operational scope); multi-channel rollout (rejected as out-of-scope for first restoration pass).
