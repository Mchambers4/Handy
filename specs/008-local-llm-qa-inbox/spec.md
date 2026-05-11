# Feature Specification: Local LLM Q&A Inbox Smoke Test (Threaded)

**Feature Branch**: `008-local-llm-qa-inbox`  
**Created**: 2026-02-07  
**Status**: Draft  
**Input**: User description: "Local LLM Q&A Inbox Smoke Test (Threaded) wired to Recording Pipeline"

## Clarifications

### Session 2026-02-07

- Q: Where should Thread and QAEntry be persisted? → A: Same storage system as transcripts.
- Q: When should a transcript-save re-run the question prompt for an existing thread? → A: Only when status is captured or error.
- Q: What is the required question prompt output format? → A: Exactly either `Q: <question>` or `NO_MORE_QUESTIONS` on a single line.
- Q: Should the smoke test include TTS for questions? → A: Text-only display; no TTS.
- Q: Should Q&A be stored only as structured entries or also appended to transcript text? → A: Store structured entries and append a rendered Q&A section to transcript text.

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Auto-Queue First Question (Priority: P1)

As a user, when a transcript is saved, I want a new Q&A thread created and a first question queued so I can immediately see what the system needs next.

**Why this priority**: This is the minimal proof that the recording pipeline triggers the local Q&A flow.

**Independent Test**: Save a new transcript and verify a thread appears in the Inbox with a single pending question or a ready-for-final state.

**Acceptance Scenarios**:

1. **Given** a transcript has just been persisted, **When** the system processes the transcript, **Then** a thread is created (or reused) with status `needs_answer` and a pending question is stored.
2. **Given** the question prompt returns the sentinel for no more questions, **When** the transcript is processed, **Then** the thread is marked `ready_for_final` without a pending question.

---

### User Story 2 - Answer and Complete One Q&A Loop (Priority: P2)

As a user, I want to answer the queued question by voice, see it appended to the transcript, and have the system advance the thread to completion with a draft narrative.

**Why this priority**: Demonstrates the end-to-end loop from question to answer to final draft output.

**Independent Test**: Open a needs-answer thread, record one answer, and verify the transcript shows a Q&A section and the thread ends in draft-ready state.

**Acceptance Scenarios**:

1. **Given** a thread with status `needs_answer`, **When** the user records an answer and it is transcribed, **Then** a QA entry is stored and the transcript text includes a delimited Q&A section.
2. **Given** a thread with a new answer appended, **When** the system re-runs the question prompt, **Then** it either queues the next question or transitions to `ready_for_final` and generates a draft narrative.
3. **Given** the prompt returns no more questions, **When** the final prompt runs, **Then** the thread transitions to `draft_ready` with a stored draft narrative.

---

### User Story 3 - Inbox Visibility and Recovery (Priority: P3)

As a user, I want to see all Q&A threads and their status in an Inbox so I can manually drive the smoke test and recover after restarts.

**Why this priority**: Provides a clear, developer-friendly way to exercise the flow and verify persistence.

**Independent Test**: Restart the app and confirm the Inbox still shows prior threads with the same status and current question.

**Acceptance Scenarios**:

1. **Given** multiple threads exist, **When** the Inbox is opened, **Then** each thread panel shows transcript identity, current status, and the current question if present.
2. **Given** the app restarts, **When** the Inbox loads, **Then** thread status, step index, and pending question match the last persisted state.

---

### Edge Cases

- What happens when the model path is missing or invalid during question/final prompts?
- How does the system behave if the question prompt returns an empty or malformed response?
- What happens if the transcript-save event fires multiple times for the same transcript?
- How does the system handle an empty or very short answer transcription?

### Assumptions

- Transcripts can be updated after initial save and can store an appended Q&A section.
- The smoke-test question prompt returns a single question on step 0 and the sentinel on step 1.
- A configured local model path exists in development environments running the smoke test.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: System MUST create or reuse a thread when a transcript is persisted and link it to that transcript.
- **FR-002**: System MUST run a question prompt for each new thread and store either a single pending question or a no-more-questions result.
- **FR-002a**: System MUST treat the question prompt output as valid only if it is exactly `Q: <question>` or `NO_MORE_QUESTIONS` on a single line.
- **FR-003**: System MUST set thread status to one of: `captured`, `needs_answer`, `ready_for_final`, `draft_ready`, `error`.
- **FR-004**: System MUST surface each thread as an Inbox item with transcript identity, status, and current question (if any).
- **FR-005**: Users MUST be able to open a needs-answer thread, view the question, and initiate voice recording for an answer.
- **FR-006**: System MUST append each answered question to the transcript in a clearly delimited Q&A section and store the structured QA entry.
- **FR-006a**: System MUST persist QAEntry items and render them into transcript text for prompt context.
- **FR-007**: System MUST re-run the question prompt after each answer and advance the thread step index without duplicating QA entries for the same step.
- **FR-007a**: System MUST skip re-running the question prompt for an existing thread unless status is `captured` or `error`.
- **FR-008**: System MUST generate and store a draft narrative when no more questions are returned and mark the thread `draft_ready`.
- **FR-009**: System MUST persist thread and QA state so Inbox status survives app restarts.
- **FR-009a**: System MUST store Thread and QAEntry in the same persistence layer as transcripts.
- **FR-010**: System MUST set thread status to `error` and store a readable error message when the model path is invalid or prompts fail.
- **FR-011**: System MUST log thread id, step index, prompt type (question/final), model path, elapsed time, and result status for each prompt run.
- **FR-012**: System MUST provide a developer-friendly manual trigger via the Inbox to run the smoke test without blocking recording flow.
- **FR-012a**: System MUST display the question text in the Inbox detail view without requiring TTS.

### Key Entities _(include if feature involves data)_

- **Thread**: Represents the Q&A lifecycle for a transcript, including status, step index, current question, draft narrative, timestamps, and last error, stored alongside the transcript.
- **QAEntry**: Represents a single question-and-answer pair tied to a thread and step index with timestamps, stored alongside the transcript.
- **Transcript**: Stores base transcript text and the rendered Q&A section used as context for prompts.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: 100% of newly saved transcripts create (or reuse) a thread and populate the Inbox within 5 seconds.
- **SC-002**: A single question-and-answer loop reaches `draft_ready` within 2 minutes of answering for 90% of attempts with a valid model path.
- **SC-003**: After a restart, 100% of existing threads load with the same status, step index, and current question as before shutdown.
- **SC-004**: When the model path is invalid, 100% of attempts transition the thread to `error` with a visible message and no app crash.
