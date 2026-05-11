# Contract: Local LLM Q&A Inbox Smoke Test

## Tauri Command: list_qa_threads

**Purpose**: List thread summaries for the Inbox.

### Success Response

```json
{
  "status": "ok",
  "data": [
    {
      "thread_id": "uuid",
      "transcript_id": 42,
      "title": "Feb 7, 9:14 AM",
      "status": "needs_answer",
      "step_index": 0,
      "current_question": "What was the reason for the contact?",
      "updated_at": "2026-02-07T14:14:11Z"
    }
  ]
}
```

### Error Response

```json
{
  "status": "error",
  "error": "Failed to load threads"
}
```

## Tauri Command: get_qa_thread

**Purpose**: Fetch thread details and QA entries.

### Request

```json
{ "thread_id": "uuid" }
```

### Success Response

```json
{
  "status": "ok",
  "data": {
    "thread_id": "uuid",
    "transcript_id": 42,
    "status": "needs_answer",
    "step_index": 0,
    "current_question": "What was the reason for the contact?",
    "draft_narrative": null,
    "last_error": null,
    "qa_entries": []
  }
}
```

## Tauri Command: start_qa_answer_recording

**Purpose**: Start answer capture for a thread using the existing recording pipeline.

### Request

```json
{ "thread_id": "uuid" }
```

### Success Response

```json
{
  "status": "ok",
  "data": {
    "thread_id": "uuid",
    "recording": true
  }
}
```

### Error Response

```json
{
  "status": "error",
  "error": "Thread not found"
}
```

## Events

- `qa-thread-updated`: emitted when a thread or QA entries are updated so the Inbox can refresh.

## Side Effects / Logging

- Logs `thread_id`, `step_index`, `prompt_kind`, `model_path`, `elapsed_ms`, `tokens_generated`, `result_status`.
