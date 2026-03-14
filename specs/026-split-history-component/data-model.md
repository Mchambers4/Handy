# Data Model — History screen refactor: split large component safely (pass 1)

## 1) HistoryScreenContainer

Represents top-level orchestration for history screen state, effects, and integration wiring.

Fields (conceptual):

- `historyEntries` (array)
- `activeRecordingId` (nullable id)
- `isInterviewMode` (boolean)
- `qaThreadDetails` (map by thread id)
- `isRecordingActive` (boolean)
- hero/menu/arming UI state flags

Validation rules:

- Side-effect lifecycle behavior remains unchanged (listener setup/cleanup and polling cadence).
- Grouping order and labels remain unchanged.
- Active-entry selection and collapse/disarm behavior remain unchanged.

State transitions:

- Loading → loaded/empty
- No active entry ↔ active entry selected
- Interview mode off ↔ on

---

## 2) HistoryHeroSectionView

Presentational entity for active/summary hero rendering.

Fields (conceptual props):

- Active incident label/content
- Interview/follow-up state indicators
- Copy/menu/arming actions and state
- Typed answer input state and errors

Validation rules:

- User-facing copy/translation keys remain unchanged.
- More-menu keyboard behavior and focus restoration remain unchanged.
- Action enable/disable semantics remain unchanged.

State transitions:

- Idle summary hero ↔ active-entry hero
- Interview flow inactive ↔ armed/waiting ↔ answered/cancelled

---

## 3) QueueGroupSection

Reusable rendering entity for one grouped queue section.

Fields:

- `groupKey` (needsAttention/analyzing/readyForReview/archived)
- `label`
- `entries[]`
- shared entry-render callbacks/flags

Validation rules:

- Group order is stable and unchanged.
- Section visibility conditions match current behavior.
- Entry rendering behavior remains equivalent to prior repeated blocks.

State transitions:

- Hidden (no entries) ↔ visible (entries > 0)

---

## 4) HistoryEntryViewContract (public compatibility entity)

Represents exact compatibility surface for entry detail component in pass 1.

Fields:

- Exported component name: `HistoryEntryComponent`
- Exported imperative ref type: `HistoryEntryActionsHandle`
- Existing prop names/types/signatures
- Existing imperative methods/signatures

Validation rules:

- Names and signatures remain exactly unchanged.
- Behavioral semantics for copy/regenerate/delete/expand actions remain unchanged.

State transitions:

- Collapsed ↔ expanded
- Delete unarmed ↔ delete armed confirmation window
- Draft/version workflow states unchanged

---

## 5) IntegrationContractSet

Represents unchanged backend/event wiring expectations used by the screen.

Fields:

- Command identifiers and payload shapes
- Event identifiers and payload shapes
- Polling interval and cleanup semantics

Validation rules:

- No command/event renames.
- No payload shape changes.
- Poll interval remains 500ms.

State transitions:

- Listener inactive ↔ active subscription lifecycle
- Poll timer stopped ↔ running
