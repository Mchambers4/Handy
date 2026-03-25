import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { HistoryEntryComponent } from "@/components/settings/history/HistorySettings";

const mockListVersions = vi.fn();
const mockGetVersion = vi.fn();
const mockCreateFromLlm = vi.fn();
const mockCreateFromManual = vi.fn();
const mockFinalizeVersion = vi.fn();
const mockSubmitPassOn = vi.fn();

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => ({
    settings: {
      auto_ai_pipeline_enabled: true,
    },
  }),
}));

vi.mock("@/hooks/useReportVersions", () => ({
  useReportVersions: () => ({
    listVersions: (...args: unknown[]) => mockListVersions(...args),
    getVersion: (...args: unknown[]) => mockGetVersion(...args),
    createFromLlm: (...args: unknown[]) => mockCreateFromLlm(...args),
    createFromManual: (...args: unknown[]) => mockCreateFromManual(...args),
    finalizeVersion: (...args: unknown[]) => mockFinalizeVersion(...args),
    submitPassOn: (...args: unknown[]) => mockSubmitPassOn(...args),
  }),
}));

describe("pass-on status flow", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("hides send when selected version is not final", async () => {
    mockListVersions.mockResolvedValue([
      {
        id: "draft-v1",
        history_entry_id: 55,
        version_number: 1,
        status: "draft",
        source_type: "manual",
        created_at: Date.now(),
        manual_modified: true,
      },
    ]);

    mockGetVersion.mockResolvedValue({
      id: "draft-v1",
      history_entry_id: 55,
      version_number: 1,
      status: "draft",
      source_type: "manual",
      created_at: Date.now(),
      content: "Draft content",
      manual_modified: true,
      metadata_json: null,
    });

    render(
      <HistoryEntryComponent
        entry={{
          id: 55,
          file_name: "sample.wav",
          timestamp: Date.now(),
          updated_at: Date.now(),
          archived_at: null,
          saved: false,
          title: "Entry",
          transcription_text: "Transcript",
          post_processed_text: null,
          post_process_prompt: null,
          draft_narrative: "Draft content",
          qa_thread_id: "thread-55",
          qa_status: "draft_ready",
          qa_current_question: null,
          qa_last_error: null,
          sync_status: "pending",
          sync_attempts: 0,
          last_sync_at: null,
          last_sync_error: null,
          transcript_clean: null,
          transcript_json: null,
        }}
        isExpanded={true}
        onSelect={vi.fn()}
        onCollapse={vi.fn()}
        showStatusIndicators={false}
        isRecordingActive={false}
        onCopyContent={vi.fn()}
        getAudioUrl={vi.fn().mockResolvedValue(null)}
        deleteAudio={vi.fn().mockResolvedValue(undefined)}
      />,
    );

    await waitFor(() => {
      expect(screen.queryByTestId("send-pass-on-55")).not.toBeInTheDocument();
    });
    expect(mockSubmitPassOn).not.toHaveBeenCalled();
  });

  it("queues pass-on and prevents duplicate send while queued", async () => {
    mockListVersions.mockResolvedValue([
      {
        id: "final-v2",
        history_entry_id: 56,
        version_number: 2,
        status: "final",
        source_type: "llm",
        created_at: Date.now(),
        manual_modified: false,
      },
      {
        id: "draft-v1",
        history_entry_id: 56,
        version_number: 1,
        status: "draft",
        source_type: "manual",
        created_at: Date.now() - 500,
        manual_modified: true,
      },
    ]);

    mockGetVersion.mockResolvedValue({
      id: "final-v2",
      history_entry_id: 56,
      version_number: 2,
      status: "final",
      source_type: "llm",
      created_at: Date.now(),
      content: "Final report",
      manual_modified: false,
      metadata_json: null,
    });

    mockSubmitPassOn.mockResolvedValue("queued");

    render(
      <HistoryEntryComponent
        entry={{
          id: 56,
          file_name: "sample.wav",
          timestamp: Date.now(),
          updated_at: Date.now(),
          archived_at: null,
          saved: false,
          title: "Entry",
          transcription_text: "Transcript",
          post_processed_text: null,
          post_process_prompt: null,
          draft_narrative: "Final report",
          qa_thread_id: "thread-56",
          qa_status: "draft_ready",
          qa_current_question: null,
          qa_last_error: null,
          sync_status: "pending",
          sync_attempts: 0,
          last_sync_at: null,
          last_sync_error: null,
          transcript_clean: null,
          transcript_json: null,
        }}
        isExpanded={true}
        onSelect={vi.fn()}
        onCollapse={vi.fn()}
        showStatusIndicators={false}
        isRecordingActive={false}
        onCopyContent={vi.fn()}
        getAudioUrl={vi.fn().mockResolvedValue(null)}
        deleteAudio={vi.fn().mockResolvedValue(undefined)}
      />,
    );

    const sendButton = await screen.findByTestId("send-pass-on-56");
    expect(sendButton).toBeEnabled();

    fireEvent.click(sendButton);

    await waitFor(() => {
      expect(mockSubmitPassOn).toHaveBeenCalledTimes(1);
      expect(mockSubmitPassOn).toHaveBeenCalledWith({
        historyEntryId: 56,
        finalVersionId: "final-v2",
      });
    });

    await waitFor(() => {
      expect(screen.getByTestId("send-pass-on-56")).toBeDisabled();
      expect(screen.getByTestId("pass-on-status-56")).toBeInTheDocument();
    });

    fireEvent.click(screen.getByTestId("send-pass-on-56"));
    expect(mockSubmitPassOn).toHaveBeenCalledTimes(1);
  });
});
