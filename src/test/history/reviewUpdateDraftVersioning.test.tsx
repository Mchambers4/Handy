import React from "react";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  HistoryEntryComponent,
  type HistoryEntryActionsHandle,
} from "@/components/settings/history/HistorySettings";

const mockRegenerateQaNarrative = vi.fn();
const mockGetHistoryEntries = vi.fn();

const mockListVersions = vi.fn();
const mockGetVersion = vi.fn();
const mockCreateFromLlm = vi.fn();
const mockCreateFromManual = vi.fn();
const mockFinalizeVersion = vi.fn();
const mockSubmitPassOn = vi.fn();

vi.mock("@/bindings", () => ({
  commands: {
    regenerateQaNarrative: (...args: unknown[]) =>
      mockRegenerateQaNarrative(...args),
    getHistoryEntries: (...args: unknown[]) => mockGetHistoryEntries(...args),
  },
}));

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

describe("review update draft versioning", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("shows Rewrite Draft when transcript exists without Q&A or draft", async () => {
    mockListVersions.mockResolvedValue([]);
    mockGetVersion.mockResolvedValue(null);

    const entry = {
      id: 102,
      file_name: "sample.wav",
      timestamp: Date.now(),
      updated_at: Date.now(),
      archived_at: null,
      saved: false,
      title: "Entry",
      transcription_text: "Officer advised driver of citation and released.",
      post_processed_text: null,
      post_process_prompt: null,
      draft_narrative: null,
      qa_thread_id: "thread-2",
      qa_status: "captured",
      qa_current_question: null,
      qa_last_error: null,
      sync_status: "pending",
      sync_attempts: 0,
      last_sync_at: null,
      last_sync_error: null,
    };

    render(
      <HistoryEntryComponent
        entry={entry}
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

    expect(await screen.findByRole("button", { name: /rewrite draft/i })).toBeInTheDocument();
  });

  it("shows Rewrite Draft even when Q&A is incomplete", async () => {
    mockListVersions.mockResolvedValue([]);

    render(
      <HistoryEntryComponent
        entry={{
          id: 104,
          file_name: "sample.wav",
          timestamp: Date.now(),
          updated_at: Date.now(),
          archived_at: null,
          saved: false,
          title: "Entry",
          transcription_text: "Narrative base transcript.",
          post_processed_text: null,
          post_process_prompt: null,
          draft_narrative: null,
          qa_thread_id: "thread-104",
          qa_status: "needs_answer",
          qa_current_question: "What direction was travel?",
          qa_last_error: null,
          sync_status: "pending",
          sync_attempts: 0,
          last_sync_at: null,
          last_sync_error: null,
        }}
        threadDetail={{
          thread_id: "thread-104",
          transcript_id: 104,
          status: "needs_answer",
          step_index: 0,
          current_question: "What direction was travel?",
          draft_narrative: null,
          last_error: null,
          qa_entries: [],
          pending_questions: [
            {
              id: 1,
              thread_id: "thread-104",
              field: "travel_direction",
              question: "What direction was travel?",
              status: "unanswered",
              order_index: 0,
              created_at: new Date().toISOString(),
              answered_at: null,
            },
          ],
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

    expect(
      await screen.findByRole("button", { name: /rewrite draft/i }),
    ).toBeInTheDocument();
  });

  it("shows Answer Question per pending Q&A item and arms that thread", async () => {
    mockListVersions.mockResolvedValue([]);

    const onArmQuestion = vi.fn();

    render(
      <HistoryEntryComponent
        entry={{
          id: 103,
          file_name: "sample.wav",
          timestamp: Date.now(),
          updated_at: Date.now(),
          archived_at: null,
          saved: false,
          title: "Entry",
          transcription_text: "Body camera transcript",
          post_processed_text: null,
          post_process_prompt: null,
          draft_narrative: null,
          qa_thread_id: "thread-103",
          qa_status: "needs_answer",
          qa_current_question: "What was the driver speed?",
          qa_last_error: null,
          sync_status: "pending",
          sync_attempts: 0,
          last_sync_at: null,
          last_sync_error: null,
        }}
        threadDetail={{
          thread_id: "thread-103",
          transcript_id: 103,
          status: "needs_answer",
          step_index: 0,
          current_question: "What was the driver speed?",
          draft_narrative: null,
          last_error: null,
          qa_entries: [],
          pending_questions: [
            {
              id: 1,
              thread_id: "thread-103",
              field: "speed",
              question: "What was the driver speed?",
              order_index: 0,
              status: "unanswered",
              created_at: new Date().toISOString(),
              answered_at: null,
            },
          ],
        }}
        isExpanded={true}
        onSelect={vi.fn()}
        onCollapse={vi.fn()}
        showStatusIndicators={false}
        isRecordingActive={false}
        onCopyContent={vi.fn()}
        getAudioUrl={vi.fn().mockResolvedValue(null)}
        deleteAudio={vi.fn().mockResolvedValue(undefined)}
        onArmQuestion={onArmQuestion}
      />,
    );

    const answerButton = await screen.findByRole("button", {
      name: /answer question/i,
    });
    expect(answerButton).toBeInTheDocument();

    fireEvent.click(answerButton);

    await waitFor(() => {
      expect(onArmQuestion).toHaveBeenCalledWith("thread-103");
    });
  });

  it("creates a new selected version on update draft and preserves prior content", async () => {
    const versionsById = new Map<string, { id: string; status: "draft" | "final"; content: string }>([
      ["v1", { id: "v1", status: "draft", content: "Original officer draft" }],
      ["v2", { id: "v2", status: "draft", content: "LLM refreshed draft" }],
    ]);

    let currentList: Array<{
      id: string;
      history_entry_id: number;
      version_number: number;
      status: "draft" | "final";
      source_type: "manual" | "llm" | "hybrid";
      created_at: number;
      manual_modified: boolean;
    }> = [
      {
        id: "v1",
        history_entry_id: 101,
        version_number: 1,
        status: "draft" as const,
        source_type: "manual" as const,
        created_at: Date.now() - 10,
        manual_modified: true,
      },
    ];

    mockListVersions.mockImplementation(async () => currentList);
    mockGetVersion.mockImplementation(async (versionId: string) => ({
      id: versionId,
      history_entry_id: 101,
      version_number: versionId === "v1" ? 1 : 2,
      status: versionsById.get(versionId)?.status ?? "draft",
      source_type: versionId === "v1" ? "manual" : "llm",
      created_at: Date.now(),
      content: versionsById.get(versionId)?.content ?? "",
      manual_modified: versionId === "v1",
      metadata_json: null,
    }));

    mockRegenerateQaNarrative.mockResolvedValue({ status: "ok", data: null });
    mockGetHistoryEntries.mockResolvedValue({
      status: "ok",
      data: [
        {
          id: 101,
          file_name: "sample.wav",
          timestamp: Date.now(),
          updated_at: Date.now(),
          archived_at: null,
          saved: false,
          title: "Sample",
          transcription_text: "Transcript",
          post_processed_text: null,
          post_process_prompt: null,
          draft_narrative: "LLM refreshed draft",
          qa_thread_id: "thread-1",
          qa_status: "draft_ready",
          qa_current_question: null,
          qa_last_error: null,
          sync_status: "pending",
          sync_attempts: 0,
          last_sync_at: null,
          last_sync_error: null,
        },
      ],
    });

    mockCreateFromLlm.mockImplementation(async () => {
      currentList = [
        {
          id: "v2",
          history_entry_id: 101,
          version_number: 2,
          status: "draft",
          source_type: "llm",
          created_at: Date.now(),
          manual_modified: false,
        },
        ...currentList,
      ];

      return { version_id: "v2" };
    });

    const entry = {
      id: 101,
      file_name: "sample.wav",
      timestamp: Date.now(),
      updated_at: Date.now(),
      archived_at: null,
      saved: false,
      title: "Entry",
      transcription_text: "Body camera transcript",
      post_processed_text: null,
      post_process_prompt: null,
      draft_narrative: "Original officer draft",
      qa_thread_id: "thread-1",
      qa_status: "draft_ready",
      qa_current_question: null,
      qa_last_error: null,
      sync_status: "pending",
      sync_attempts: 0,
      last_sync_at: null,
      last_sync_error: null,
    };

    const actionsRef = React.createRef<HistoryEntryActionsHandle>();

    render(
      <HistoryEntryComponent
        ref={actionsRef}
        entry={entry}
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
      expect(screen.getByDisplayValue("Original officer draft")).toBeInTheDocument();
    });

    await actionsRef.current?.regenerateNarrative();

    await waitFor(() => {
      expect(mockCreateFromLlm).toHaveBeenCalledWith({
        historyEntryId: 101,
        content: "LLM refreshed draft",
        sourceType: "llm",
      });
    });

    await waitFor(() => {
      expect(
        screen.getByRole("option", { name: /Version 2/i }),
      ).toBeInTheDocument();
    });

    expect(versionsById.get("v1")?.content).toBe("Original officer draft");
    expect(mockGetVersion).toHaveBeenCalledWith("v1");
    expect(mockGetVersion).toHaveBeenCalledWith("v2");
  });
});
