# Data Model

## Post-Processing Prompt

- **Fields**:
  - `id`: Stable identifier
  - `name`: One of Cleanup, Q&A, Report
  - `prompt`: Prompt text
- **Validation**:
  - `name` must match one of the three supported prompts
  - `prompt` must be non-empty

## Provider Selection

- **Fields**:
  - `provider_id`: `internal` or external provider id
  - `base_url` (external only)
  - `model` (external only)
- **Validation**:
  - `provider_id` must exist in provider list
  - External provider selections require configured model

## Post-Processing Pipeline Run

- **Fields**:
  - `input_transcript`: Raw transcript text
  - `cleaned_transcript`: Cleanup output
  - `qa_rounds`: Array of interim Q&A question/answer pairs
  - `report_output`: Final output
  - `provider_id`: Selected provider
  - `status`: `pending`, `running`, `failed`, `completed`
- **Validation**:
  - `qa_rounds` length <= 2
  - `report_output` required when status is `completed`

## Relationships

- A Pipeline Run references a Provider Selection and consumes the three Prompt definitions.
