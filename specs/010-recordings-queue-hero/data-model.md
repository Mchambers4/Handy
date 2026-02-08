# Data Model: Recordings Queue Review Surface

## Entities

### Recording

- **Purpose**: A captured session containing transcript, clarifications, and draft narrative.
- **Fields**:
  - `id` (string)
  - `recordedAt` (datetime)
  - `queueState` (QueueState)
  - `transcript` (string)
  - `clarificationQuestions` (ClarificationQuestion[])
  - `draftNarrative` (DraftNarrative | null)

### QueueState

- **Purpose**: Status used for grouping in the queue.
- **Values**:
  - `needs_attention`
  - `ready_for_review`
  - `archived` (optional grouping for earlier items)

### ClarificationQuestion

- **Purpose**: Follow-up prompt that may require an answer.
- **Fields**:
  - `id` (string)
  - `question` (string)
  - `answer` (string | null)
  - `createdAt` (datetime)

### DraftNarrative

- **Purpose**: Output-ready narrative text for copy actions.
- **Fields**:
  - `text` (string)
  - `updatedAt` (datetime)

### CopyConfirmation

- **Purpose**: UI acknowledgement shown after copy actions.
- **Fields**:
  - `message` (string)
  - `timestamp` (datetime)

## Relationships

- Recording has many ClarificationQuestion entries.
- Recording has zero or one DraftNarrative.
- QueueState is derived from ClarificationQuestion completion.

## Validation Rules

- `queueState = needs_attention` when any ClarificationQuestion has `answer = null`.
- `queueState = ready_for_review` when all ClarificationQuestion entries are answered.
- Hero prioritization selects the oldest unanswered ClarificationQuestion across all recordings (FIFO).
- If DraftNarrative is null or empty, copy actions are hidden and the UI shows "No narrative yet".
