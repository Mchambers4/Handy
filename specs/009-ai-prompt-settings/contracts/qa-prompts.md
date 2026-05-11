# Contract: AI Prompt Settings

## Tauri Command: change_qa_question_prompt_setting

**Purpose**: Update the global Q and A question prompt template.

### Request

```json
{ "prompt": "string" }
```

### Success Response

```json
{ "status": "ok", "data": true }
```

### Error Response

```json
{ "status": "error", "error": "Prompt must be non-empty" }
```

## Tauri Command: change_qa_report_prompt_setting

**Purpose**: Update the global report-generation prompt template.

### Request

```json
{ "prompt": "string" }
```

### Success Response

```json
{ "status": "ok", "data": true }
```

### Error Response

```json
{ "status": "error", "error": "Prompt exceeds 8000 characters" }
```

## Events

- `settings-updated`: emitted when prompt settings are successfully updated so the UI can refresh.

## Side Effects / Logging

- Log prompt updates with prompt type and length (not full content).
