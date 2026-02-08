# Data Model: LLM Model Dropdown

## Entities

### LLM Model

Represents an available GGUF model option and its download status.

- **Fields**
  - `id` (string, stable identifier)
  - `name` (string)
  - `filename` (string, GGUF filename)
  - `url` (string, download source)
  - `size_mb` (number)
  - `is_downloaded` (boolean)
  - `is_downloading` (boolean)
  - `partial_size` (number, bytes)

- **Validation Rules**
  - `id` must be unique.
  - `filename` must end with `.gguf`.
  - `url` must be present for downloadable models.

### LLM Model Selection

Represents the persisted active LLM model selection.

- **Fields**
  - `selected_model_id` (string or null)
  - `updated_at` (timestamp)

- **Validation Rules**
  - `selected_model_id` must reference a known LLM model when set.

### LLM Download Status

Represents download progress for an in-flight model download.

- **Fields**
  - `model_id` (string)
  - `downloaded` (number, bytes)
  - `total` (number, bytes)
  - `percentage` (number, 0-100)

- **Validation Rules**
  - `percentage` must be clamped between 0 and 100.

## Relationships

- LLM Model Selection references LLM Model by `selected_model_id`.
- LLM Download Status references LLM Model by `model_id`.

## State Transitions

- Not downloaded -> Downloading -> Downloaded
- Downloaded -> Deleting -> Not downloaded
- Selected -> Deleted -> Auto-select first available downloaded model
- No downloaded models on pipeline start -> Auto-download default model -> Selected
