import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import NotesView from "@/components/notes/NotesView";
import { commands } from "@/bindings";

vi.mock("@/components/notes/NotesEditor", () => ({
  default: ({ value, onChange, onBlur }: any) => (
    <textarea
      data-testid="notes-editor"
      value={value}
      onChange={(event) => onChange(event.target.value)}
      onBlur={onBlur}
    />
  ),
}));

vi.mock("@/bindings", () => ({
  commands: {
    listNotes: vi.fn(),
    createNote: vi.fn(),
    getNote: vi.fn(),
    updateNote: vi.fn(),
    deleteNote: vi.fn(),
  },
}));

describe("Notes autosave", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  it("debounces saves by 400ms", async () => {
    const note = {
      id: "note-1",
      title: null,
      body: "initial",
      created_at: "2026-02-06T00:00:00Z",
      updated_at: "2026-02-06T00:00:00Z",
      deleted_at: null,
    };

    (commands.listNotes as any).mockResolvedValue({ status: "ok", data: [note] });
    (commands.updateNote as any).mockResolvedValue({
      status: "ok",
      data: { ...note, body: "updated" },
    });

    render(<NotesView />);

    const editor = await screen.findByTestId("notes-editor");

    fireEvent.change(editor, { target: { value: "updated" } });

    vi.advanceTimersByTime(399);
    expect(commands.updateNote).not.toHaveBeenCalled();

    vi.advanceTimersByTime(1);

    await waitFor(() => {
      expect(commands.updateNote).toHaveBeenCalledTimes(1);
    });
  });
});
