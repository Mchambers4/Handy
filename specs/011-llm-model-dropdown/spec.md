# Feature Specification: LLM Model Dropdown

**Feature Branch**: `011-llm-model-dropdown`  
**Created**: February 8, 2026  
**Status**: Draft  
**Input**: User description: "Add a second dropdown in the footer that mirrors the existing voice model dropdown in UI and behavior (status light, caret/text, menu layout, download progress, close on outside click/Esc). This new dropdown manages “LLM” GGUF models with two initial options: “Meta-Llama-3.1-8B-Instruct-Q5_K_M.gguf” and “Llama-3.2-3B-Instruct-Q4_K_M.gguf”. The dropdown should list downloaded models, offer downloads for missing ones, show download progress, allow deletion, and persist the selected model. The selected LLM model must override any existing settings-based model selection in the pipeline; remove the settings-based model selection entirely. The pipeline must always use the currently selected LLM model from this new dropdown. Ensure the behavior (events, state updates, error handling, auto-refresh on download completion) matches the voice model selector."

## Clarifications

### Session 2026-02-08

- Q: Should the new LLM dropdown follow the current voice model dropdown visibility (debug-only), or be always visible in the footer? → A: Match voice dropdown visibility (debug-only).
- Q: If the active LLM model is deleted or missing, what should happen before the next pipeline run? → A: Auto-select the first available downloaded LLM model and continue.
- Q: If no LLM models are downloaded yet when the pipeline is about to run, what should happen? → A: Auto-start downloading a default LLM model and run when ready (default is "Llama-3.2-3B-Instruct-Q4_K_M.gguf").

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Download and Select an LLM Model (Priority: P1)

As a user, I can open a new LLM model dropdown in the footer, download one of the available GGUF models, and set it as the active LLM model so that future processing uses it.

**Why this priority**: This is the core value of the feature: users need a reliable way to obtain and activate the LLM model used by the pipeline.

**Independent Test**: Can be fully tested by opening the dropdown, downloading a model, selecting it, and verifying that subsequent pipeline runs use the selected model.

**Acceptance Scenarios**:

1. **Given** no LLM models are downloaded, **When** the user opens the LLM dropdown, **Then** they see the two available GGUF model options with download actions.
2. **Given** a model download completes, **When** the user selects that model in the dropdown, **Then** it becomes the active LLM model for subsequent pipeline runs.
3. **Given** no LLM models are downloaded, **When** the pipeline is triggered, **Then** the system auto-starts downloading "Llama-3.2-3B-Instruct-Q4_K_M.gguf" and runs the pipeline once the download completes.

---

### User Story 2 - Manage Downloaded LLM Models (Priority: P2)

As a user, I can delete downloaded LLM models from the dropdown so the list stays clean and only contains models I still want.

**Why this priority**: Once multiple models are downloaded, users need a way to remove unused models without affecting their current workflow.

**Independent Test**: Can be tested by deleting a downloaded model and confirming it is removed from the list while other models remain available.

**Acceptance Scenarios**:

1. **Given** multiple LLM models are downloaded, **When** the user deletes a non-active model, **Then** the deleted model is removed from the list and the active selection remains unchanged.
2. **Given** the active LLM model is deleted and another downloaded model exists, **When** the next pipeline run starts, **Then** the system auto-selects the first available downloaded model.

---

### User Story 3 - See Status and Errors During LLM Model Downloads (Priority: P3)

As a user, I can see download progress and error states for LLM models in the dropdown so I can understand what is happening and retry if needed.

**Why this priority**: Downloads can take time and may fail; clear feedback keeps the workflow understandable and recoverable.

**Independent Test**: Can be tested by starting a download, observing progress updates, and simulating a failure to confirm an error is shown without blocking other actions.

**Acceptance Scenarios**:

1. **Given** a model is downloading, **When** the user opens the dropdown, **Then** they see progress updates for that model.

---

### Edge Cases

- Download fails or is interrupted and the model remains unavailable.
- User deletes the currently selected LLM model.
- No LLM models are downloaded and the user closes and reopens the app.
- Multiple LLM model downloads are started sequentially.
- The app restarts while a download is in progress.
- The pipeline is triggered when no LLM models are available.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: The system MUST display a second footer dropdown for LLM models that mirrors the existing voice model dropdown’s visible behavior (status light, caret/text, menu layout, open/close behavior, and progress display) and follows the same debug-only visibility rule.
- **FR-002**: The LLM dropdown MUST offer exactly two initial GGUF model options: "Meta-Llama-3.1-8B-Instruct-Q5_K_M.gguf" and "Llama-3.2-3B-Instruct-Q4_K_M.gguf".
- **FR-003**: Users MUST be able to download any LLM model that is not yet downloaded from the dropdown.
- **FR-004**: The system MUST show download progress for LLM model downloads in the dropdown.
- **FR-005**: Users MUST be able to delete downloaded LLM models from the dropdown.
- **FR-006**: The system MUST persist the selected LLM model across app restarts.
- **FR-007**: The pipeline MUST always use the LLM model selected in the new dropdown for subsequent processing.
- **FR-008**: The settings-based LLM model selection MUST be removed and MUST no longer influence the pipeline.
- **FR-009**: The dropdown MUST refresh its model list after a download completes or a model is deleted.
- **FR-010**: If the active LLM model becomes unavailable (e.g., deleted), the system MUST auto-select the first available downloaded LLM model before the next pipeline run.
- **FR-011**: LLM model download errors MUST be visible to the user and MUST not prevent access to the dropdown or other downloaded models.
- **FR-012**: If no LLM models are downloaded when a pipeline run starts, the system MUST auto-start downloading "Llama-3.2-3B-Instruct-Q4_K_M.gguf" and run the pipeline once the download completes.

### Key Entities _(include if feature involves data)_

- **LLM Model**: A downloadable GGUF model option with attributes such as name, download status, and size.
- **LLM Model Selection**: The persisted reference to the currently active LLM model.
- **LLM Download Status**: The current progress and error state for a model download.

## Assumptions

- The LLM dropdown is shown only when the voice model dropdown is shown (debug-only).
- The two specified GGUF models are available for users to download from a reliable source.
- The pipeline can load and run the two specified GGUF models once downloaded.

## Dependencies

- Access to the model files for download and deletion.
- Persistent storage for downloaded models and the selected model reference.

## Out of Scope

- Adding additional LLM models beyond the two specified options.
- Advanced model search, tagging, or filtering.
- Automatic model updates or background download scheduling.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: 95% of users can locate the LLM dropdown and start a download within 30 seconds of opening the app.
- **SC-002**: 100% of LLM model selections persist across app restarts in verification tests.
- **SC-003**: 95% of users can switch to a different downloaded LLM model within 30 seconds.
- **SC-004**: 100% of pipeline runs after a selection change use the newly selected LLM model in verification tests.
