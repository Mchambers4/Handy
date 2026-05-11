# Handy Development Guidelines

Auto-generated from all feature plans. Last updated: 2026-02-05

## Active Technologies

- Rust (stable, Tauri 2 backend), TypeScript/React (Vite frontend) + Tauri state + events, existing model managers (`model.rs`, `llm_models.rs`), existing Q&A manager (`qa.rs`), existing settings store (`settings.rs`), Piper CLI subprocess integration (018-piper-tts-playback)
- App data filesystem for models and temp WAV files; existing tauri-plugin-store-backed settings persistence (018-piper-tts-playback)
- Rust (Tauri 2 backend, edition 2021), TypeScript + React (Vite frontend) + Tauri 2, tauri-specta, reqwest, tokio, futures-util, tauri-plugin-store, existing `ModelManager`/`LlmModelManager`/`TtsManager` (019-model-provisioning-gate)
- App data filesystem (`models`, `llm_models`, `tts_models`) + persisted settings/store metadata (019-model-provisioning-gate)
- Rust (edition 2021, Tauri 2 backend), TypeScript/React (Vite frontend) + Tauri command/state system, existing `TtsManager`, settings store (`tauri-plugin-store`), HTTP client (`reqwest`), existing QA playback hooks in `actions.rs` (020-azure-external-tts)
- Existing app settings store for non-secret endpoint values; OS-backed secure secret storage for token API key; in-memory token cache per app session (020-azure-external-tts)
- Rust (edition 2021, Tauri 2 backend), TypeScript/React (Vite frontend) + Tauri command/state system, `rusqlite` + `rusqlite_migration`, Specta-generated command bindings, React + Zustand UI state, i18next translations (021-archive-list-view)
- Local SQLite database (`history.db`, table `transcription_history`) and local recording files (021-archive-list-view)
- Rust (edition 2021, Tauri 2 backend), TypeScript/React (Vite frontend) + Tauri command/event system, existing Rust managers, React + Zustand stores, i18next, existing Tailwind/component primitives (022-debug-log-view)
- In-memory session buffer only (no persistent log storage) (022-debug-log-view)
- Rust 2021 (Tauri backend), TypeScript + React (Vite frontend) + Tauri command/event system, serde/specta bindings, existing backend managers, Zustand store, i18next UI localization (023-telemetry-v1-signals)
- Bounded local telemetry store persisted across app restarts (ring-buffer semantics) (023-telemetry-v1-signals)
- Rust 2021 (Tauri backend), TypeScript + React (Vite frontend) + Tauri command/event system, reqwest networking, zip archive handling in backend, serde/specta bindings, Zustand onboarding state, i18next UI localization (024-model-bundle-onboarding)
- Filesystem under Tauri app-data directory (`models/`, `tts_models/`, `llm_models/`, temporary downloads) (024-model-bundle-onboarding)
- Rust 2021 (Tauri backend), TypeScript + React (Vite frontend) + Tauri command/event system, SQLite persistence layer in backend history manager, serde/specta bindings, React hooks/stores, i18next UI localization (025-officer-review-finalize)
- SQLite database (new `report_versions` table plus indexes; existing history entry table linkage) (025-officer-review-finalize)
- TypeScript 5.6 + React 18 frontend, Rust 2021 backend (unchanged in this pass) + React, react-i18next, Zustand, Tauri API/event bridge, existing UI components (`Button`, `AudioPlayer`) (026-split-history-component)
- N/A (no schema/data-model persistence changes in pass 1) (026-split-history-component)

- Rust 2021 (Rust 1.93), TypeScript (Vite/React) + Tauri 2.x, tauri-plugin-store, tauri-plugin-log, Bun (013-build-flag-disable)
- Tauri store (local file-backed settings) (013-build-flag-disable)
- Rust (stable) backend, TypeScript/React frontend + Tauri, tauri-plugin-global-shortcut, handy-keys, Zustand, i18next (016-quick-hotkey-qa)
- Existing settings store and history/QA persistence (SQLite via managers) (016-quick-hotkey-qa)
- Rust (stable) backend, TypeScript/React frontend, YAML CI workflows + Tauri v2, `tauri-plugin-updater`, GitHub Actions, `tauri-apps/tauri-action` (017-reenable-auto-updates)
- Tauri settings store + static HTTPS-hosted updater metadata/artifacts (017-reenable-auto-updates)
- Rust (stable), TypeScript/React, YAML GitHub Actions workflows + Tauri v2, `tauri-plugin-updater`, GitHub Actions, `tauri-apps/tauri-action` (017-reenable-auto-updates)
- Tauri settings store + fork-hosted HTTPS updater metadata/artifacts (017-reenable-auto-updates)

- Rust (edition 2021), TypeScript 5.6, React 18, Tauri 2.9.x + tauri, tauri-plugin-store, serde, zustand, react, vite (009-ai-prompt-settings)
- Tauri store (settings_store.json) for app settings; SQLite for history (unaffected) (009-ai-prompt-settings)
- TypeScript ~5.6.3 (React 18.3), Rust 2021 (Tauri 2.9) + React, Vite, Tailwind CSS, Zustand, Tauri APIs (010-recordings-queue-hero)
- N/A (no new storage for this UI-only change) (010-recordings-queue-hero)
- Rust (stable) backend, TypeScript/React frontend + Tauri, React, Vite, tokio, reqwest, transcribe_rs (011-llm-model-dropdown)
- Tauri app data directory + settings store (011-llm-model-dropdown)
- Rust (Tauri backend), TypeScript/React (frontend) + Tauri, tauri-plugin-store, React, Vite, Specta bindings (012-post-processing-pipeline)
- Tauri store (settings persisted locally) (012-post-processing-pipeline)

- Rust (stable), TypeScript 5.6, React 18, Tauri 2 + tauri, rusqlite, rusqlite_migration, tauri-plugin-store, tauri-specta, Vite (002-history-sync-status)
- SQLite (history.db) and recordings on disk (002-history-sync-status)
- TypeScript 5.6, React 18.3, Rust 2021 + Tauri 2.9, Tailwind CSS 4, Zustand, rusqlite + rusqlite_migration, CodeMirror 6 (add) (003-local-notes-ghost-typeahead)
- SQLite in app data directory (rusqlite) (003-local-notes-ghost-typeahead)
- Rust 2021 (backend), TypeScript 5.6 + React 18 (frontend) + Tauri 2.9, tokio, reqwest, rusqlite, serde; frontend React, Zustand, i18next (006-sync-notes-mock)
- SQLite via rusqlite (notes.db, history.db) (006-sync-notes-mock)
- Rust (stable via Cargo), TypeScript/React (Vite) + Tauri, tauri-plugin-log, tokio, React, llama.cpp (new, vendored), cmake crate (build integration) (007-embedded-llama-hello)
- Tauri settings store (JSON) and local filesystem for GGUF model (007-embedded-llama-hello)
- Rust (edition 2021), TypeScript 5.6, React 18, Tauri 2.9.x + tauri, tauri-plugin-log, rusqlite + rusqlite_migration, uuid, react, zustand, vite (008-local-llm-qa-inbox)
- SQLite in app data dir (history.db for transcripts, notes.db for notes); threads will live in history.db (008-local-llm-qa-inbox)

- Rust (edition 2021), TypeScript ~5.6, React 18.3, Tauri 2.9.1 + Tauri 2.x, React, Vite 6.x, Tailwind CSS 4.x, tauri-specta 2.x (001-fork-capability-inventory)

## Project Structure

```text
src/
tests/
```

## Commands

cargo test; cargo clippy

## Code Style

Rust (edition 2021), TypeScript ~5.6, React 18.3, Tauri 2.9.1: Follow standard conventions

## Recent Changes

- 026-split-history-component: Added TypeScript 5.6 + React 18 frontend, Rust 2021 backend (unchanged in this pass) + React, react-i18next, Zustand, Tauri API/event bridge, existing UI components (`Button`, `AudioPlayer`)
- 025-officer-review-finalize: Added Rust 2021 (Tauri backend), TypeScript + React (Vite frontend) + Tauri command/event system, SQLite persistence layer in backend history manager, serde/specta bindings, React hooks/stores, i18next UI localization
- 024-model-bundle-onboarding: Added Rust 2021 (Tauri backend), TypeScript + React (Vite frontend) + Tauri command/event system, reqwest networking, zip archive handling in backend, serde/specta bindings, Zustand onboarding state, i18next UI localization

<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
