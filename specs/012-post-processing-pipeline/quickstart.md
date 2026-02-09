# Quickstart

## Goal

Validate that post-processing uses the selected provider (Internal or external), runs Cleanup → Q&A Loop → Report, and errors fast when a step fails.

## Steps

1. Open Debug settings and enable Post Processing.
2. In Post Process settings, edit the Cleanup, Q&A, and Report prompts and save each one.
3. Select Internal and run a transcription that triggers Q&A; answer any prompts and confirm the final output is the Report output.
4. Switch to an external provider, configure model/api key as needed, and repeat the transcription to confirm the same flow with the remote LLM.
5. Simulate a provider failure (invalid model or API key) and verify the pipeline surfaces an error without output.

## Expected Results

- Cleanup runs first, then Q&A (max two rounds), then Report output.
- Prompt edits persist across restarts.
- Provider selection routes the LLM engine accordingly.
- Failures stop the pipeline and surface an error.
