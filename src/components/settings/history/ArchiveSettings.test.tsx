import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ArchiveSettings } from "./ArchiveSettings";

const mockListArchivedHistoryEntries = vi.fn();
const mockUnarchiveHistoryEntry = vi.fn();

vi.mock("@/bindings", () => ({
  commands: {
    listArchivedHistoryEntries: (...args: unknown[]) =>
      mockListArchivedHistoryEntries(...args),
    unarchiveHistoryEntry: (...args: unknown[]) =>
      mockUnarchiveHistoryEntry(...args),
  },
}));

describe("ArchiveSettings", () => {
  beforeEach(() => {
    mockListArchivedHistoryEntries.mockReset();
    mockUnarchiveHistoryEntry.mockReset();
  });

  it("renders empty state when there are no archived entries", async () => {
    mockListArchivedHistoryEntries.mockResolvedValue({
      status: "ok",
      data: {
        items: [],
        offset: 0,
        limit: 50,
        has_previous: false,
        has_next: false,
        total: null,
      },
    });

    render(<ArchiveSettings />);

    await waitFor(() => {
      expect(
        screen.getByText("No archived transcripts yet."),
      ).toBeInTheDocument();
    });

    expect(mockListArchivedHistoryEntries).toHaveBeenCalledWith({
      limit: 50,
      offset: 0,
      query: null,
      date_from: null,
      date_to: null,
    });
  });

  it("supports next-page pagination and unarchive refresh", async () => {
    mockListArchivedHistoryEntries
      .mockResolvedValueOnce({
        status: "ok",
        data: {
          items: [
            {
              id: 10,
              file_name: "recording-10.wav",
              timestamp: 1000,
              updated_at: 1001,
              archived_at: 2000,
              saved: false,
              title: "Case 10",
              transcription_text: "Transcript 10",
              post_processed_text: null,
              post_process_prompt: null,
              draft_narrative: null,
              qa_thread_id: null,
              qa_status: null,
              qa_current_question: null,
              qa_last_error: null,
              sync_status: "pending",
              sync_attempts: 0,
              last_sync_at: null,
              last_sync_error: null,
            },
          ],
          offset: 0,
          limit: 50,
          has_previous: false,
          has_next: true,
          total: null,
        },
      })
      .mockResolvedValueOnce({
        status: "ok",
        data: {
          items: [
            {
              id: 11,
              file_name: "recording-11.wav",
              timestamp: 1002,
              updated_at: 1003,
              archived_at: 1999,
              saved: false,
              title: "Case 11",
              transcription_text: "Transcript 11",
              post_processed_text: null,
              post_process_prompt: null,
              draft_narrative: null,
              qa_thread_id: null,
              qa_status: null,
              qa_current_question: null,
              qa_last_error: null,
              sync_status: "pending",
              sync_attempts: 0,
              last_sync_at: null,
              last_sync_error: null,
            },
          ],
          offset: 50,
          limit: 50,
          has_previous: true,
          has_next: false,
          total: null,
        },
      })
      .mockResolvedValueOnce({
        status: "ok",
        data: {
          items: [],
          offset: 50,
          limit: 50,
          has_previous: true,
          has_next: false,
          total: null,
        },
      });

    mockUnarchiveHistoryEntry.mockResolvedValue({
      status: "ok",
      data: {
        id: 11,
        state: "active",
        changed: true,
      },
    });

    render(<ArchiveSettings />);

    await waitFor(() => {
      expect(screen.getByText("Case 10")).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Next" }));

    await waitFor(() => {
      expect(screen.getByText("Case 11")).toBeInTheDocument();
    });

    expect(mockListArchivedHistoryEntries).toHaveBeenNthCalledWith(2, {
      limit: 50,
      offset: 50,
      query: null,
      date_from: null,
      date_to: null,
    });

    fireEvent.click(screen.getByRole("button", { name: "Unarchive" }));

    await waitFor(() => {
      expect(mockUnarchiveHistoryEntry).toHaveBeenCalledWith(11);
    });

    await waitFor(() => {
      expect(mockListArchivedHistoryEntries).toHaveBeenCalledTimes(3);
    });
  });
});
