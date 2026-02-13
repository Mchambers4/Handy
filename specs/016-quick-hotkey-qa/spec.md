# Feature Specification: Quick Hotkey Q&A Entry

**Feature Branch**: `016-quick-hotkey-qa`  
**Created**: 2026-02-12  
**Status**: Draft  
**Input**: User description: "Push-to-talk must always record transcription. A quick hotkey press should open the app, expand the first recording that needs attention, and enter Q&A answer mode equivalent to pressing Answer Questions in the UI."

## Clarifications

### Session 2026-02-12

- Q: For a quick hotkey tap when no recording needs attention, which behavior should be the product rule? → A: Simply do nothing.
- Q: When a quick tap is detected while a transcription recording is already active, what should happen? → A: Ignore tap and continue recording uninterrupted.
- Q: How should the quick-tap duration threshold be defined for this feature? → A: Fixed 250 ms.

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Preserve Push-to-Talk Recording (Priority: P1)

As a user, when I hold the record hotkey, the system should continue to capture and transcribe speech exactly as push-to-talk does today.

**Why this priority**: This is the core product behavior and is explicitly non-negotiable.

**Independent Test**: Hold the hotkey for a normal recording session and verify a transcription entry is produced with no Q&A auto-navigation side effects.

**Acceptance Scenarios**:

1. **Given** the app is running and push-to-talk recording is available, **When** the user presses and holds the record hotkey for longer than quick-press duration, **Then** recording starts on press and stops on release, producing a transcription as normal.
2. **Given** the user performs a long hold recording while there are incidents needing attention, **When** recording completes, **Then** the app does not auto-enter Q&A mode solely because of the hold interaction.

---

### User Story 2 - Quick Press Enters Q&A Workflow (Priority: P1)

As a user, when I quickly tap the record hotkey once, I want the app to behave like pressing the Answer Questions action so I can immediately answer follow-up questions.

**Why this priority**: This is the requested new capability and directly reduces interaction steps during follow-up workflows.

**Independent Test**: With at least one recording needing attention, perform a quick tap and verify the app opens, selects the first needs-attention recording, and enters interview/question-answering mode.

**Acceptance Scenarios**:

1. **Given** at least one recording needs attention, **When** the user quick-presses the record hotkey, **Then** the app window is brought to the foreground.
2. **Given** at least one recording needs attention, **When** the user quick-presses the record hotkey, **Then** the first needs-attention recording is selected and expanded.
3. **Given** the selected recording has answerable follow-up questions, **When** the quick-press flow completes, **Then** interview mode is entered and the system is armed as if Answer Questions was clicked.

---

### User Story 3 - Prevent Gesture Conflict Between Hold and Tap (Priority: P2)

As a user, I need clear separation between hold-to-record and quick-tap-to-answer so one gesture does not trigger the wrong workflow.

**Why this priority**: Prevents false triggers and ensures confidence in hotkey behavior.

**Independent Test**: Execute repeated quick taps and repeated long holds and verify each gesture consistently triggers only its intended behavior.

**Acceptance Scenarios**:

1. **Given** a quick press interaction, **When** the gesture is classified as quick tap, **Then** standard push-to-talk transcription recording is not started for that gesture.
2. **Given** a hold interaction, **When** the gesture is classified as hold, **Then** the quick-tap Q&A entry workflow is not triggered for that gesture.

### Edge Cases

- No recordings need attention when user quick-presses hotkey.
- App is minimized or hidden to tray when quick-press occurs.
- A recording is already in progress when user quick-presses hotkey.
- Interview mode is already active when quick-press occurs.
- Multiple needs-attention recordings exist and ordering determines which is “first”.
- User quick-presses repeatedly in rapid succession.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: The system MUST keep push-to-talk recording as the default and primary behavior for the record hotkey.
- **FR-002**: The system MUST support two distinct hotkey interaction intents for the same record hotkey: hold-to-record and quick-tap-to-answer.
- **FR-003**: The system MUST classify each hotkey interaction as either quick tap or hold using a deterministic duration rule.
- **FR-004**: For interactions classified as hold, the system MUST perform normal push-to-talk transcription recording behavior.
- **FR-005**: For interactions classified as quick tap with at least one needs-attention recording, the system MUST bring the application window to the foreground.
- **FR-006**: For interactions classified as quick tap, the system MUST locate the first recording in needs-attention state according to the queue ordering shown to users.
- **FR-007**: For interactions classified as quick tap, the system MUST select and expand that recording.
- **FR-008**: For interactions classified as quick tap and a valid needs-attention target, the system MUST enter interview/Q&A answer mode equivalent to triggering the existing Answer Questions UI action.
- **FR-009**: The system MUST ensure quick-tap and hold workflows are mutually exclusive for any single hotkey interaction.
- **FR-010**: If no needs-attention recording exists on quick tap, the system MUST perform no action (no focus change, no selection change, no interview-mode change, and no recording-state change).
- **FR-011**: If quick tap occurs while recording is active, the system MUST ignore the quick tap and preserve current recording flow unchanged (no focus, selection, interview-mode, or recording-state changes).
- **FR-012**: The system MUST provide predictable behavior under repeated rapid taps by preventing duplicate or conflicting interview-mode activation.

### Assumptions

- A quick tap is defined as press-and-release within 250 milliseconds.
- “First recording that needs attention” follows the same user-visible ordering already used in the needs-attention queue.
- Entering interview mode through hotkey should reuse the same user-facing state transitions and safeguards as clicking Answer Questions.

### Key Entities _(include if feature involves data)_

- **Hotkey Interaction**: A single press/release cycle of the record hotkey, including derived interaction intent (quick tap or hold).
- **Needs-Attention Recording**: A recording item requiring follow-up answers and eligible for interview-mode entry.
- **Interview Session State**: The active Q&A answering state associated with a selected recording, including whether answering is armed and currently active.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: In validation runs, 100% of long-hold interactions still produce normal transcription recording behavior.
- **SC-002**: In validation runs with at least one needs-attention item, at least 95% of quick taps bring the app forward, select the first needs-attention recording, and enter interview mode in a single interaction.
- **SC-003**: In mixed interaction testing, fewer than 1% of hotkey interactions are misclassified (tap interpreted as hold or hold interpreted as tap).
- **SC-004**: In rapid repeated tap testing, the system maintains a single coherent interview session state without duplicate activations or contradictory UI states.
