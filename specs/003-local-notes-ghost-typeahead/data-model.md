# Data Model: Local Notes with Ghost Typeahead

## Entities

### Note

Represents a single plain-text note stored locally.

- **Fields**:
  - id: string (UUID)
  - title: string | null
  - body: string
  - created_at: datetime (UTC)
  - updated_at: datetime (UTC)
  - deleted_at: datetime | null
- **Validation rules**:
  - id is required and unique
  - body is required (may be empty string)
  - created_at and updated_at are required
  - deleted_at is null for active notes

### Suggestion

Transient inline suggestion rendered at the editor cursor.

- **Fields**:
  - note_id: string
  - cursor_offset: number
  - text: string
  - request_id: number
- **Validation rules**:
  - text can be empty (no suggestion)
  - cursor_offset must map to a valid position in the current note body

### SaveState

Represents the autosave status of the active note.

- **Fields**:
  - note_id: string
  - status: "idle" | "saving" | "error"
  - last_saved_at: datetime | null
  - last_error: string | null

## Relationships

- Note 1..\* Suggestion: a suggestion is always tied to a single note and cursor position.
- Note 1..1 SaveState: a note has one active save status at a time.

## State Transitions

### Note lifecycle

- new -> saved
- saved -> dirty (on edit)
- dirty -> saving -> saved
- saved or dirty -> deleted (soft delete)

### Suggestion lifecycle

- none -> pending (debounced request)
- pending -> visible (non-empty suggestion)
- visible -> accepted (Tab) or dismissed (Esc, cursor move, edit)
- accepted -> none
- dismissed -> none
