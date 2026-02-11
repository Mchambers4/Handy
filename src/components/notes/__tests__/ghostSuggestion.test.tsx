import { render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import NotesEditor from "@/components/notes/NotesEditor";

const getEditorContent = (container: HTMLElement) =>
  container.querySelector(".cm-content") as HTMLElement;

const getGhostText = (container: HTMLElement) =>
  container.querySelector(".cm-ghost-text") as HTMLElement | null;

describe("Ghost suggestions", () => {
  it("accepts suggestion with Tab", async () => {
    const onChange = vi.fn();
    const provider = {
      getSuggestion: vi.fn().mockResolvedValue({ text: "at", requestId: 1 }),
    };

    const user = userEvent.setup();

    const { container } = render(
      <NotesEditor
        value=""
        onChange={onChange}
        suggestionDelayMs={0}
        suggestionProvider={provider}
      />,
    );

    await user.click(getEditorContent(container));
    await user.type(getEditorContent(container), "th");

    await waitFor(() => {
      expect(getGhostText(container)).not.toBeNull();
    });

    await user.keyboard("{Tab}");

    await waitFor(() => {
      expect(onChange).toHaveBeenLastCalledWith("that");
    });
  });

  it("dismisses suggestion with Escape", async () => {
    const onChange = vi.fn();
    const provider = {
      getSuggestion: vi.fn().mockResolvedValue({ text: "at", requestId: 1 }),
    };

    const user = userEvent.setup();

    const { container } = render(
      <NotesEditor
        value=""
        onChange={onChange}
        suggestionDelayMs={0}
        suggestionProvider={provider}
      />,
    );

    await user.click(getEditorContent(container));
    await user.type(getEditorContent(container), "th");

    await waitFor(() => {
      expect(getGhostText(container)).not.toBeNull();
    });

    await user.keyboard("{Escape}");

    await waitFor(() => {
      expect(getGhostText(container)).toBeNull();
    });
  });
});
