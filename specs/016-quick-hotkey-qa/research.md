# Research: Quick Hotkey Q&A Entry

## Decision 1: Classify tap vs hold in shared backend shortcut handler

- **Decision**: Implement gesture timing classification in the shared shortcut event path so both shortcut implementations (`tauri` and `handy_keys`) use identical logic.
- **Rationale**: `src-tauri/src/shortcut/handler.rs` is already the converged entrypoint receiving `is_pressed` from both backends; centralizing avoids behavior drift and duplicate timing logic.
- **Alternatives considered**: Per-backend classification in `tauri_impl.rs` and `handy_keys.rs` (rejected due to duplication and risk of inconsistent thresholds).

## Decision 2: Treat quick tap as a dedicated intent only when invariants pass

- **Decision**: A quick tap (<=250ms) routes to “enter Q&A for first needs-attention” only if (a) not currently recording and (b) at least one needs-attention target exists; otherwise it is a strict no-op.
- **Rationale**: This directly satisfies clarified requirements FR-010/FR-011 and prevents accidental recording interruptions or surprise focus changes.
- **Alternatives considered**: Falling back to recording behavior or always focusing app on quick tap (rejected because clarifications explicitly require doing nothing in no-target/active-recording cases).

## Decision 3: Reuse existing queue semantics for first needs-attention target

- **Decision**: Determine target based on existing needs-attention ordering used by history queue grouping, not a new sorting rule.
- **Rationale**: Keeps hotkey behavior consistent with UI expectations and avoids dual definitions of “first incident needing attention.”
- **Alternatives considered**: Selecting newest/oldest by timestamp directly in shortcut layer (rejected because it may diverge from visible queue ordering behavior).

## Decision 4: Use backend-to-frontend event to request interview activation

- **Decision**: Backend emits a dedicated event payload (target recording/thread) after quick-tap qualification; frontend listens and performs the same state transitions as the existing Answer Questions action path.
- **Rationale**: Backend owns global hotkey and window focus; frontend owns history selection/interview state in Zustand and component logic. Event handoff preserves separation of concerns.
- **Alternatives considered**: Forcing backend-driven store mutations or synthetic UI clicks (rejected as brittle and harder to test).

## Decision 5: Reuse existing window focus pattern

- **Decision**: Bring app to front using existing main-window show/focus pattern already used in backend (`get_webview_window("main")`, `show`, `set_focus`).
- **Rationale**: Consistent with current tray and single-instance behavior; minimizes platform-specific surprises.
- **Alternatives considered**: Frontend-only focus attempts (rejected because global hotkey handling is backend-originated and app may be hidden/minimized).
