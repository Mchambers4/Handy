# Quickstart — History screen refactor: split large component safely (pass 1)

## Prerequisites

- Install dependencies: `bun install`
- Active branch: `026-split-history-component`
- Existing local model/runtime setup for launching the app

## 1) Build/type/lint baseline

1. Run `bunx tsc --noEmit`
2. Run `bun run lint`

Expected:

- No new TypeScript errors.
- No new lint regressions.

## 2) Run targeted tests

1. Run `bun run vitest --run src/test/history/reviewUpdateDraftVersioning.test.tsx`

Expected:

- Targeted history workflow test passes.

## 3) Launch app and open History screen

1. Run `bun run tauri dev`
2. Open Settings → History with representative entries across queue groups.

Expected:

- Screen loads with same labels, grouping order, and active-entry behavior.

## 4) Verify active-entry and hero parity

1. Select an incident from queue.
2. Expand/collapse selected and non-selected entries.
3. Use hero actions: copy narrative/report, open more-menu, archive confirm behavior.

Expected:

- Selection, expansion, copy, menu keyboard navigation, and focus restoration match baseline behavior.

## 5) Verify interview/QA parity

1. Enter interview flow for entry with follow-up questions.
2. Arm answer capture via hotkey path, cancel, and submit typed answer.
3. Regenerate follow-up questions.

Expected:

- Arming/cancel state transitions and question flow match baseline behavior.
- Error and helper text behavior remains unchanged.

## 6) Verify report version workflow parity

1. Regenerate/update draft.
2. Save draft.
3. Finalize report.
4. Start new draft from final.
5. Send pass-on.

Expected:

- Version selector/editability behavior and action enable/disable states are unchanged.
- Pass-on sending states and labels are unchanged.

## 7) Verify integration timing/cleanup parity

1. Keep History screen open while events occur (history update, thread update, pass-on/version updates).
2. Navigate away/back and re-open menu/interview flows.

Expected:

- Event-driven refresh behavior remains intact.
- Polling interval remains 500ms.
- No duplicate listeners or stale armed/menu states appear after transitions.

## Minimum Acceptance Checklist

- Hero section and queue-group rendering extracted to separate modules.
- `HistoryEntryComponent` exported component/ref names and signatures unchanged.
- No command/event name or payload changes.
- Queue group ordering/labels unchanged.
- Manual smoke parity complete with no user-visible regressions.

## Implementation Progress (Phased)

### Phase 1–2 Started (2026-03-01)

- Added shared history module scaffold and foundational presentational type/config files.
- Wired queue group rendering to shared group-order metadata and a shared entry render adapter.
- Preserved existing command/event/polling flow and queue-group ordering behavior.

### Phase 3 In Progress (2026-03-01)

- Extracted hero and queue-group presentational sections into `HistoryHeroSection.tsx` and `HistoryQueueGroupSection.tsx`.
- Wired `HistorySettings.tsx` to use extracted components while preserving existing callbacks and state ownership.
- Ran `bunx tsc --noEmit` → PASS.
- Ran `bun run vitest --run src/test/history/reviewUpdateDraftVersioning.test.tsx` → PASS (8 tests).

### Phase 4 In Progress (2026-03-01)

- Extracted follow-up Q&A expanded panel into `HistoryEntryFollowUpPanel.tsx`.
- Extracted report version/editor expanded panel into `HistoryEntryReportPanel.tsx`.
- Rewired `HistoryEntryComponent` to pass callback/state props to extracted panels with behavior preserved.
- Ran `bunx tsc --noEmit` → PASS.
- Ran `bun run vitest --run src/test/history/reviewUpdateDraftVersioning.test.tsx` → PASS (8 tests).
- Ran `bun run lint` → PASS.

### Phase 5–6 Static Verification (2026-03-01)

- Verified more-menu accessibility semantics preserved in `HistoryHeroSection.tsx` (`aria-haspopup`, `aria-expanded`, `aria-controls`, `role=menu`, keyboard handlers).
- Verified collapsed-entry keyboard activation semantics preserved in `HistorySettings.tsx` (`role=button`, `tabIndex`, `handleCollapsedKeyDown`).
- Verified focus restoration/menu-item focus behavior remains in `HistorySettings.tsx`.
- Reconciled command/event identifier parity against `contracts/history-screen-refactor.openapi.yaml`; no renames introduced in `HistorySettings.tsx`.

### Final Validation Snapshot (2026-03-01)

- Measured `HistorySettings.tsx` line count: **1148** lines (baseline: 2826; reduction: **1678 lines / ~59.4%**).
- Ran `bun run vitest --run src/test/history/reviewUpdateDraftVersioning.test.tsx` → PASS (8/8).
- Ran `bun run lint` → PASS.
- Existing non-blocking React test warning remains in targeted test output (`act(...)` warning), unchanged from prior runs.

### Manual Validation Status

- Manual UI smoke checklist items confirmed complete in interactive app run (`bun run tauri dev`):
  - US1 parity smoke complete (selection/expand/copy/menu/archive flow)
  - US3 accessibility/keyboard smoke complete (menu keys/focus restore/collapsed-entry keyboard activate)
  - Final end-to-end quickstart validation complete
