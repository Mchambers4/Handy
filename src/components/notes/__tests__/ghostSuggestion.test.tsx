import { render, waitFor } from "@testing-library/react";
import { describe, expect, it, vi, beforeEach, afterEach } from "vitest";
import NotesEditor from "@/components/notes/NotesEditor";

const getEditorContent = (container: HTMLElement) =>
  container.querySelector(".cm-content") as HTMLElement;

const getGhostText = (container: HTMLElement) =>
  container.querySelector(".cm-ghost-text") as HTMLElement | null;

describe("Ghost suggestions", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("accepts suggestion with Tab", async () => {
    const onChange = vi.fn();
    const provider = {
      getSuggestion: vi.fn().mockResolvedValue({ text: "at" }),
    };

    const { container } = render(
      <NotesEditor
        value="th"
        onChange={onChange}
        suggestionDelayMs={0}
        suggestionProvider={provider}
      />,
    );

    vi.runAllTimers();

    await waitFor(() => {
      expect(getGhostText(container)).not.toBeNull();
    });

    getEditorContent(container).dispatchEvent(
      new KeyboardEvent("keydown", { key: "Tab", bubbles: true }),
    );

    await waitFor(() => {
      expect(onChange).toHaveBeenCalledWith("that");
    });
  });

  it("dismisses suggestion with Escape", async () => {
    const onChange = vi.fn();
    const provider = {
      getSuggestion: vi.fn().mockResolvedValue({ text: "at" }),
    };

    const { container } = render(
      <NotesEditor
        value="th"
        onChange={onChange}
        suggestionDelayMs={0}
        suggestionProvider={provider}
      />,
    );

    vi.runAllTimers();

    await waitFor(() => {
      expect(getGhostText(container)).not.toBeNull();
    });

    getEditorContent(container).dispatchEvent(
      new KeyboardEvent("keydown", { key: "Escape", bubbles: true }),
    );

    await waitFor(() => {
      expect(getGhostText(container)).toBeNull();
    });
  });
});
