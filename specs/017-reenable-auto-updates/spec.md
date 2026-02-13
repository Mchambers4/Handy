# Feature Specification: Re-enable Custom Auto Updates

**Feature Branch**: `[017-reenable-auto-updates]`  
**Created**: 2026-02-12  
**Status**: Draft  
**Input**: User description: "Automatic updates. We need to re-enable the built in Handy automatic updating feature, but we need to change the url and signing key to point to our own build. I'll need a howto on setting that up so that we replicate the handy path as much as possible. There will be a good bit of human process, I'm sure I'll need to provision keys or whatever, so we'll have to work together on this one"

## Clarifications

### Session 2026-02-12

- Q: What migration strategy should be used for existing users when switching updater URL/key? → A: Hard cutover requiring manual reinstall for all existing users before new auto-updates apply.
- Q: What update channel scope should be supported in this feature? → A: Stable-only channel for all update metadata and artifacts.
- Q: Where should update signing keys be managed and used? → A: CI-managed signing with private material stored in secured CI secrets/key vault and used in release workflow.
- Q: Which client platforms are in scope for this feature? → A: Windows only; macOS and Linux are deferred.
- Q: What hosting access model should be used for update metadata/artifacts? → A: Public HTTPS read access for clients with write access restricted to CI/release pipeline.
- Q: Who owns the updater endpoint and signing trust chain for this feature? → A: The fork maintainer owns and controls endpoint URLs, signing keys, and release publication for their forked builds (replicating Handy's updater pattern, not using Handy-owned infrastructure).
- Q: How should updater endpoint/public key be configured in fork builds? → A: Build/release-time configuration from fork-controlled CI secrets/variables, shipped as fixed app config.

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Receive Trusted Updates After Reinstall (Priority: P1)

As a fork user, I want clear reinstall guidance and then trusted automatic updates from the fork-managed update source so I can stay current on the new update chain.

**Why this priority**: Re-establishing reliable in-app updates is the core user value and reduces friction and support burden immediately.

**Independent Test**: Can be fully tested by starting from a pre-cutover installed build, completing the documented reinstall to bootstrap onto the new update chain, publishing a newer signed build, and confirming the user can discover and complete update installation.

**Acceptance Scenarios**:

1. **Given** a user on a pre-cutover build, **When** they follow documented reinstall steps and run the new build, **Then** the app is on the fork-managed update source and trust key.
2. **Given** a discovered update package with a valid signature from the configured trust key, **When** the user installs the update, **Then** the app updates successfully and reopens on the new version.
3. **Given** an update package with an invalid or mismatched signature, **When** update verification runs, **Then** installation is blocked and the user is informed that the update cannot be trusted.

---

### User Story 2 - Operate Release Process (Priority: P2)

As a release manager, I want a documented, repeatable process to provision signing material, publish update metadata, and release signed artifacts so updates are safe and predictable.

**Why this priority**: Even with working updater code, the feature fails without an operational path for key provisioning, signing, and publishing.

**Independent Test**: Can be fully tested by following the runbook end-to-end with a clean environment and completing one successful release publication without undocumented steps.

**Acceptance Scenarios**:

1. **Given** a new maintainer with repository access, **When** they follow the runbook, **Then** they can provision required credentials and prepare a release-ready signing setup.
2. **Given** a release candidate, **When** the manager follows the publication steps, **Then** update metadata and artifacts are published in the expected structure and become discoverable by clients.
3. **Given** release completion, **When** post-release verification is performed, **Then** documented checks confirm clients can retrieve and trust the update.

---

### User Story 3 - Handle Operational Failures Safely (Priority: P3)

As an operator, I want clear failure handling guidance for key, URL, and publication issues so I can recover quickly without distributing unsafe updates.

**Why this priority**: Update systems must fail safely; clear recovery steps reduce downtime and prevent accidental trust bypasses.

**Independent Test**: Can be fully tested by simulating common failure states (bad signature, unreachable URL, stale metadata) and confirming the documented recovery path restores healthy behavior.

**Acceptance Scenarios**:

1. **Given** update endpoint outage, **When** clients attempt update checks, **Then** users receive a non-destructive error and the app remains usable on current version.
2. **Given** signing key compromise or suspected compromise, **When** operators execute emergency steps, **Then** new releases can be re-established with replacement trust material and a documented migration path.
3. **Given** publication metadata is malformed, **When** validation checks run before release announcement, **Then** release promotion is blocked until metadata is corrected.

---

### Edge Cases

- Client is multiple versions behind and must still discover a valid update path from the new source.
- Release metadata is reachable but references a missing artifact.
- Update artifacts are available but signed with a superseded or incorrect key.
- User is offline during check and reconnects later.
- Endpoint serves stale cached metadata while a newer release is expected.
- Windows release artifact is missing or not yet published during cutover.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: The application MUST support automatic update checks using a maintainer-configurable update source URL owned by the fork maintainer.
- **FR-002**: The application MUST verify update authenticity using a maintainer-configurable public trust key before allowing installation.
- **FR-003**: The application MUST reject update installation when signature verification fails, and MUST not alter the installed application in that case.
- **FR-004**: The release process MUST define a single authoritative source for update metadata and signed artifacts for Windows.
- **FR-005**: The project MUST include a step-by-step operational guide describing key provisioning, secure key handling expectations, release signing, publication, and verification.
- **FR-006**: The operational guide MUST include a first-release bootstrap path and a recurring release path, each with explicit prerequisites and expected outputs.
- **FR-007**: The operational guide MUST include failure and rollback procedures for at least: invalid signature, unreachable update endpoint, malformed metadata, and key rotation.
- **FR-008**: The release workflow MUST include a verification checkpoint that confirms update discovery and trust validation before a release is announced as available.
- **FR-009**: Configuration values required for update URL and trust key MUST be documented with clear ownership and change-control responsibilities.
- **FR-010**: The feature scope MUST preserve the existing user-facing update experience, except for source/trust changes required to use fork-managed infrastructure.
- **FR-011**: The migration strategy MUST be a hard cutover where all pre-cutover installs require a manual reinstall to join the new updater trust chain.
- **FR-012**: The runbook MUST define user-facing reinstall instructions and support handoff steps for the cutover window.
- **FR-013**: The updater publication scope for this feature MUST be a single `stable` channel with no additional beta, prerelease, or nightly channels.
- **FR-014**: The runbook MUST describe validation and promotion steps for the stable channel only.
- **FR-015**: Release signing MUST be executed by CI workflows using protected secrets or key-vault backed credentials; manual local signing by individual maintainers is out of scope for standard releases.
- **FR-016**: The runbook MUST define CI access controls, approval gates, and audit expectations for signing operations.
- **FR-017**: This feature MUST support auto-update cutover for Windows only; macOS and Linux update migration are explicitly out of scope.
- **FR-018**: Update metadata and artifacts MUST be served from a public HTTPS endpoint reachable by Windows clients without client-side authentication.
- **FR-019**: Write/publish permissions for update metadata and artifacts MUST be restricted to approved CI/release workflows and not granted to general users.
- **FR-020**: Updater endpoint URL(s) and public trust key MUST be injected at build/release time from fork-controlled CI variables/secrets and embedded as fixed application configuration.
- **FR-021**: Runtime user-editable updater endpoint/key settings are out of scope for this feature.

### Key Entities _(include if feature involves data)_

- **Update Source**: Public HTTPS location where clients retrieve update metadata and artifacts; includes URL, ownership, read availability expectations, and controlled write policy.
- **Trust Key**: Public verification identity embedded in client configuration; linked to a corresponding private signing key held by release operators.
- **Signing Credential Store**: Protected CI secret store or key vault containing private signing material and access policy for release workflows.
- **Signed Release Artifact**: Distributed Windows update package for a version; includes version identity, integrity signature, and publication status.
- **Release Runbook**: Human-operable procedure defining prerequisites, release steps, verification checks, rollback, and incident response actions.
- **Update Metadata Record**: Structured declaration of latest eligible release per platform for the single stable channel, including artifact locations and signature references.

### Assumptions

- The fork maintainer retains control of update hosting location and signing process.
- Existing app users on pre-cutover builds are expected to perform a one-time manual reinstall to move to the new updater trust chain.
- Release operators can administer CI secret/key-vault access without direct disclosure of private signing material.
- At least one non-production validation environment is available for dry-run release verification.
- Windows clients are expected to access update metadata/artifacts without interactive authentication.
- Fork release pipelines can provide environment-specific endpoint/key values at build time without requiring runtime client reconfiguration.

### Dependencies

- Provisioning and secure storage of signing credentials by authorized maintainers.
- Availability of hosted infrastructure for update metadata and artifacts.
- Documented ownership for release approvals and emergency key rotation decisions.
- Access to representative client builds for update verification prior to public release.
- Stable-channel publication path remains consistently available for Windows clients.
- CI platform supports protected secrets/key-vault integration and release approval workflows.
- Hosting platform supports public HTTPS read access and CI-restricted write access controls.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: 95% of eligible Windows clients in validation testing discover a new release from the fork-managed source within 60 seconds of initiating update check.
- **SC-002**: 100% of invalidly signed test artifacts are rejected during update validation, with zero successful installations.
- **SC-003**: A newly onboarded release manager can complete a documented first-release dry run in 90 minutes or less without missing steps.
- **SC-004**: 100% of public releases include completed pre-announcement verification evidence recorded in the release checklist.
- **SC-005**: Update-related support incidents caused by missing/unclear release steps are reduced by at least 50% within two release cycles after rollout.
