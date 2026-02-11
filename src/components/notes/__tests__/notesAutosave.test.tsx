import { render, screen, fireEvent, act } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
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

vi.mock("@/hooks/useTranscriptTypeaheadProvider", () => ({
  useTranscriptTypeaheadProvider: () => ({
    provider: {
      getSuggestion: vi.fn().mockResolvedValue({ text: "", requestId: 0 }),
      setTranscripts: vi.fn(),
    },
    transcriptCount: 0,
    transcriptEntries: [],
  }),
}));

describe("Notes autosave", () => {
  it("debounces saves by 400ms", async () => {
    const note = {
      id: "note-1",
      title: null,
      body: "initial",
      created_at: "2026-02-06T00:00:00Z",
      updated_at: "2026-02-06T00:00:00Z",
      deleted_at: null,
    };

    (commands.listNotes as any).mockResolvedValue({
      status: "ok",
      data: [note],
    });
    (commands.createNote as any).mockResolvedValue({
      status: "ok",
      data: {
        ...note,
        id: "note-typeahead",
        title: "Typeahead Buffer (System)",
      },
    });
    (commands.updateNote as any).mockResolvedValue({
      status: "ok",
      data: { ...note, body: "updated" },
    });

    render(<NotesView />);

    const editor = await screen.findByTestId("notes-editor");

    vi.useFakeTimers();

    fireEvent.change(editor, { target: { value: "updated" } });

    try {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(399);
      });
      expect(commands.updateNote).not.toHaveBeenCalled();

      await act(async () => {
        await vi.advanceTimersByTimeAsync(1);
        await vi.runAllTimersAsync();
      });

      expect(commands.updateNote).toHaveBeenCalledTimes(1);
    } finally {
      vi.useRealTimers();
    }
  });
});
