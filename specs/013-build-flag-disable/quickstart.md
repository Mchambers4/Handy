# Quickstart

## Build With Internal LLM Enabled (Default)

1. Ensure the llama.cpp submodule is present.
2. Run a standard build:

```bash
bun run tauri build
```

## Build With Internal LLM Disabled

1. Disable the internal LLM feature at build time:

```bash
bun run tauri build -- --no-default-features
```

2. Verify the Internal provider is unavailable in the post-processing list.
3. Run a post-processing flow with an external provider.

## Build With Internal LLM Explicitly Enabled

If you disable default features globally, re-enable Internal explicitly:

```bash
bun run tauri build -- --features internal-llm
```
