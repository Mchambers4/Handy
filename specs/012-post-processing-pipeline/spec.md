# Feature Specification: Post-Processing Pipeline

**Feature Branch**: `012-post-processing-pipeline`  
**Created**: 2026-02-08  
**Status**: Draft  
**Input**: User description: "Re-enable post processing via debug setting and integrate into pipeline. The two prompts in debug settings need to be part of this feature as prompts in the list. We should not be able to create new prompts. We need to edit existing prompts. Prompts are Cleanup, Q&A, Report, editable here. Provider needs an Internal option to use internal pipeline; selecting another provider uses external provider. Add a first step in pipeline, cleaning, to process raw transcript for spelling and other things."

## User Scenarios & Testing _(mandatory)_

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.

  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - Enable Post-Processing Pipeline (Priority: P1)

As a power user, I can enable or disable post processing from the Debug settings so I can control whether my transcriptions go through the post-processing pipeline.

**Why this priority**: This is the gate for the entire feature and enables downstream configuration.

**Independent Test**: Toggle post processing on and off and confirm the pipeline activates only when enabled.

**Acceptance Scenarios**:

1. **Given** post processing is disabled, **When** I enable it in Debug settings, **Then** post processing becomes visible in the UI.
2. **Given** post processing is enabled, **When** I disable it in Debug settings, **Then** post processing becomes invisible in the UI.

---

### User Story 2 - Manage Post-Processing Prompts (Priority: P2)

As a power user, I can edit the Cleanup, Q&A, and Report prompts so I can tune how the post-processing pipeline behaves.

**Why this priority**: Prompt editing is required to adjust output quality and aligns with the existing debug prompt workflow.

**Independent Test**: Edit each prompt and verify the updated text is persisted and used by the pipeline.

**Acceptance Scenarios**:

1. **Given** the prompt list is visible, **When** I edit the Cleanup prompt and save, **Then** the updated Cleanup prompt is stored and used by the pipeline.
2. **Given** the prompt list is visible, **When** I edit the Q&A or Report prompt and save, **Then** the updated prompt is stored and used by the pipeline.
3. **Given** the prompt list is visible, **When** I look for an option to create a new prompt, **Then** no create action is available.
4. **Given** the pipeline is running, **When** the Q&A loop produces a follow-up question, **Then** the UI asks the interim question before continuing to Report.

---

### User Story 3 - Choose Processing Provider (Priority: P3)

As a power user, I can select Internal or an external provider so I can route post processing through the desired pipeline.

**Why this priority**: Provider choice determines where post processing runs and must be explicit for testing and troubleshooting.

**Independent Test**: Switch between Internal and an external provider and verify the selected route is used for subsequent runs.

**Acceptance Scenarios**:

1. **Given** post processing is enabled, **When** I select Internal as the provider, **Then** post processing uses the internal pipeline, which is the current behavior.
2. **Given** post processing is enabled, **When** I select an external provider, **Then** post processing uses the selected external provider.

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

- Post processing is enabled but the provider selection is missing or invalid.
- A required prompt (Cleanup, Q&A, Report) is empty or missing.
- The selected provider is unavailable and post processing fails fast.
- Post processing fails mid-pipeline and an error is surfaced without producing output.
- Cleaning produces no changes and should still pass the original transcript forward.

## Requirements _(mandatory)_

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: System MUST provide a Debug setting to enable or disable post processing.
- **FR-001a**: The post-processing toggle MUST be available only in Debug settings.
- **FR-002**: System MUST include the prompts named Cleanup, Q&A, and Report in the post-processing prompt list.
- **FR-003**: Users MUST be able to edit the Cleanup, Q&A, and Report prompts.
- **FR-004**: Users MUST NOT be able to create additional post-processing prompts.
- **FR-005**: System MUST store prompt edits and reuse them for subsequent post-processing runs.
- **FR-006**: System MUST add an Internal option to the provider selector.
- **FR-007**: When Internal is selected, the post-processing pipeline MUST use the internal processing path.
- **FR-008**: When an external provider is selected, the post-processing pipeline MUST use that external provider.
- **FR-008a**: When an external provider is selected, it MUST run the same Cleanup, Q&A, and Report steps as the internal pipeline.
- **FR-009**: Post processing MUST begin with a Cleanup step that processes raw transcripts for spelling and related corrections before downstream steps.
- **FR-010**: The Cleanup step MUST feed its output into subsequent pipeline steps when post processing is enabled.
- **FR-011**: The pipeline MUST follow the sequence Cleanup → Q&A Loop → Report.
- **FR-012**: If post processing fails, the system MUST surface an error and stop the pipeline without producing output.
- **FR-013**: The Report prompt output MUST be the final transcription output, with Cleanup and Q&A feeding into it.
- **FR-014**: The UI flow for Q&A prompts MUST continue to function, with only the LLM provider swapped when external providers are selected.
- **FR-015**: The Q&A loop MUST run for at most two rounds before proceeding to Report.

### Acceptance Criteria

- When post processing is enabled, subsequent transcriptions are routed through the selected post-processing pipeline.
- The Debug post-processing toggle controls whether post processing is visible in the UI.
- The prompt list contains exactly Cleanup, Q&A, and Report, and no prompt creation action is offered.
- Edits to Cleanup, Q&A, and Report prompts are saved and used in later post-processing runs.
- The provider selector includes Internal and at least one external option; the selected option is used for the next run.
- External providers apply Cleanup, Q&A, and Report in the same order as Internal.
- The Cleanup step runs before the Q&A and Report steps when post processing is enabled.
- Q&A loop questions are surfaced to the user before the Report step runs.
- When post processing fails, an error is surfaced and no output is produced.
- The final output comes from the Report prompt step.
- The Q&A loop runs a maximum of two rounds.

### Key Entities _(include if feature involves data)_

- **Post-Processing Prompt**: Named prompt content for Cleanup, Q&A, and Report, including the latest saved edits.
- **Provider Selection**: The chosen processing route (Internal or a specific external provider) used for the pipeline.
- **Post-Processing Pipeline Run**: A single processing pass that applies Cleanup and downstream steps to a transcript.

## Assumptions

- Debug settings remain accessible to the intended power users.
- The internal processing pipeline is available for post-processing when Internal is selected.
- Users who choose an external provider can supply any required configuration.
- The existing Q&A UI flow remains in place; provider selection only changes which LLM is used.
- The pipeline flow and UI already exist; the change is limited to swapping the LLM engine from local to remote.

## Dependencies

- Availability of the internal post-processing pipeline for Cleanup, Q&A, and Report steps.
- External provider access when an external provider is selected.

## Out of Scope

- Adding new prompt types beyond Cleanup, Q&A, and Report.
- Providing a prompt creation workflow.
- Rebuilding or redesigning the existing Q&A pipeline UI.
- Altering pipeline behavior beyond the LLM engine swap.

## Clarifications

### Session 2026-02-08

- Q: Should external providers run the full Cleanup → Q&A → Report pipeline, or a reduced set? → A: External providers run Cleanup → Q&A → Report using the same prompts.
- Q: What should happen if post-processing fails? → A: Error fast with no output.
- Q: How should the post-processing toggle behave? → A: Debug-only toggle controls pipeline run on next transcription.
- Q: Which step should produce the final output? → A: Report output is final; Cleanup and Q&A feed into it.
- Q: What is the pipeline order? → A: Cleanup → Q&A Loop → Report, with interim Q&A questions asked.
- Q: What is the maximum Q&A loop rounds? → A: Two rounds maximum.
- Q: Is new UI or pipeline logic needed? → A: No, only swap the LLM engine from local to remote.

## Success Criteria _(mandatory)_

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: Users can enable or disable post processing from Debug settings in under 30 seconds without guidance.
- **SC-002**: Edited Cleanup, Q&A, and Report prompts persist across app restarts in 100% of manual verification tests.
- **SC-003**: Switching between Internal and external providers changes the routing for the next post-processing run in 100% of manual verification tests.
- **SC-004**: At least 95% of post-processing runs complete with a non-empty output when enabled and configured.
