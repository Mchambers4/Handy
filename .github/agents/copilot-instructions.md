# Handy Development Guidelines

Auto-generated from all feature plans. Last updated: 2026-02-05

## Active Technologies
- Rust (stable), TypeScript 5.6, React 18, Tauri 2 + tauri, rusqlite, rusqlite_migration, tauri-plugin-store, tauri-specta, Vite (002-history-sync-status)
- SQLite (history.db) and recordings on disk (002-history-sync-status)
- TypeScript 5.6, React 18.3, Rust 2021 + Tauri 2.9, Tailwind CSS 4, Zustand, rusqlite + rusqlite_migration, CodeMirror 6 (add) (003-local-notes-ghost-typeahead)
- SQLite in app data directory (rusqlite) (003-local-notes-ghost-typeahead)
- Rust 2021 (backend), TypeScript 5.6 + React 18 (frontend) + Tauri 2.9, tokio, reqwest, rusqlite, serde; frontend React, Zustand, i18next (006-sync-notes-mock)
- SQLite via rusqlite (notes.db, history.db) (006-sync-notes-mock)
- Rust (stable via Cargo), TypeScript/React (Vite) + Tauri, tauri-plugin-log, tokio, React, llama.cpp (new, vendored), cmake crate (build integration) (007-embedded-llama-hello)
- Tauri settings store (JSON) and local filesystem for GGUF model (007-embedded-llama-hello)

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
- 007-embedded-llama-hello: Added Rust (stable via Cargo), TypeScript/React (Vite) + Tauri, tauri-plugin-log, tokio, React, llama.cpp (new, vendored), cmake crate (build integration)
- 006-sync-notes-mock: Added Rust 2021 (backend), TypeScript 5.6 + React 18 (frontend) + Tauri 2.9, tokio, reqwest, rusqlite, serde; frontend React, Zustand, i18next
- 003-local-notes-ghost-typeahead: Added TypeScript 5.6, React 18.3, Rust 2021 + Tauri 2.9, Tailwind CSS 4, Zustand, rusqlite + rusqlite_migration, CodeMirror 6 (add)


<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
