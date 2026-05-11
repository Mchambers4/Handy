# Data Model: AI Prompt Settings

## Overview

Prompt settings are global per device and stored in the existing app settings store (`settings_store.json`). They are not versioned.

## Entities

### PromptSetting (global)

Represents a single prompt type stored in settings.

Fields:

- `prompt_type` (string, required): `qa_question` | `qa_report`
- `prompt_text` (string, required): user-editable prompt template
- `updated_at` (string, optional): ISO-8601 timestamp of last update

Validation rules:

- `prompt_text` must be non-empty after trimming.
- `prompt_text` length must be <= 8,000 characters.

### AppSettings (existing)

Add fields to the settings object:

- `qa_question_prompt` (string, required): prompt template for question selection
- `qa_report_prompt` (string, required): prompt template for report generation
- `qa_prompts_updated_at` (string, optional): timestamp for the last prompt update (shared)

## Relationships

- `AppSettings` owns the global `PromptSetting` values.
