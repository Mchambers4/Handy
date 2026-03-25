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
const mockInvoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => mockInvoke(...args),
}));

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
    mockInvoke.mockResolvedValue(null);
  });

  it("hides the versions dropdown when there are no versions and no drafts", async () => {
    mockListVersions.mockResolvedValue([]);

    render(
      <HistoryEntryComponent
        entry={{
          id: 901,
          file_name: "sample.wav",
          timestamp: Date.now(),
          updated_at: Date.now(),
          archived_at: null,
          saved: false,
          title: "Entry",
          transcription_text: "Transcript",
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
      expect(mockListVersions).toHaveBeenCalledWith(901);
    });

    expect(screen.queryByRole("combobox")).not.toBeInTheDocument();
    expect(
      screen.queryByText("settings.history.viewVersions"),
    ).not.toBeInTheDocument();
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
          transcript_clean: null,
          transcript_json: null,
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

    expect(
      await screen.findByRole("button", {
        name: /create draft|update draft|rewrite draft/i,
      }),
    ).toBeInTheDocument();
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
          transcript_clean: null,
          transcript_json: null,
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
      await screen.findByRole("button", {
        name: /create draft|update draft|rewrite draft/i,
      }),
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
          transcript_clean: null,
          transcript_json: null,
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

  it("keeps Answer Question enabled and shows answer for answered items", async () => {
    mockListVersions.mockResolvedValue([]);

    const onArmQuestion = vi.fn();

    render(
      <HistoryEntryComponent
        entry={{
          id: 106,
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
          qa_thread_id: "thread-106",
          qa_status: "needs_answer",
          qa_current_question: null,
          qa_last_error: null,
          sync_status: "pending",
          sync_attempts: 0,
          last_sync_at: null,
          last_sync_error: null,
          transcript_clean: null,
          transcript_json: null,
        }}
        threadDetail={{
          thread_id: "thread-106",
          transcript_id: 106,
          status: "needs_answer",
          step_index: 1,
          current_question: null,
          draft_narrative: null,
          last_error: null,
          qa_entries: [
            {
              thread_id: "thread-106",
              step_index: 0,
              question: "What direction was travel?",
              answer: "Southbound on Sugar Mill.",
              created_at: new Date().toISOString(),
            },
          ],
          pending_questions: [
            {
              id: 1,
              thread_id: "thread-106",
              field: "travel_direction",
              question: "What direction was travel?",
              order_index: 0,
              status: "answered",
              created_at: new Date().toISOString(),
              answered_at: new Date().toISOString(),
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

    expect(
      await screen.findByText("Southbound on Sugar Mill."),
    ).toBeInTheDocument();

    const answerButton = await screen.findByRole("button", {
      name: /answer question/i,
    });
    expect(answerButton).toBeEnabled();

    fireEvent.click(answerButton);

    await waitFor(() => {
      expect(onArmQuestion).toHaveBeenCalledWith("thread-106");
    });
  });

  it("updates Record/Review/Report dots from user progression actions", async () => {
    type VersionSummary = {
      id: string;
      history_entry_id: number;
      version_number: number;
      status: "draft" | "final";
      source_type: "manual" | "llm" | "hybrid";
      created_at: number;
      manual_modified: boolean;
    };

    const versionDetails = new Map<
      string,
      {
        id: string;
        history_entry_id: number;
        version_number: number;
        status: "draft" | "final";
        source_type: "manual" | "llm" | "hybrid";
        created_at: number;
        content: string;
        manual_modified: boolean;
        metadata_json: null;
      }
    >();

    let currentList: VersionSummary[] = [];

    mockListVersions.mockImplementation(async () => currentList);
    mockGetVersion.mockImplementation(async (versionId: string) => {
      const version = versionDetails.get(versionId);
      if (!version) {
        throw new Error(`Unknown version ${versionId}`);
      }
      return version;
    });

    mockRegenerateQaNarrative.mockResolvedValue({ status: "ok", data: null });
    mockGetHistoryEntries.mockResolvedValue({
      status: "ok",
      data: [
        {
          id: 150,
          file_name: "sample.wav",
          timestamp: Date.now(),
          updated_at: Date.now(),
          archived_at: null,
          saved: false,
          title: "Entry",
          transcription_text: "Body camera transcript",
          post_processed_text: null,
          post_process_prompt: null,
          draft_narrative: "Draft narrative v1",
          qa_thread_id: "thread-150",
          qa_status: "captured",
          qa_current_question: null,
          qa_last_error: null,
          sync_status: "pending",
          sync_attempts: 0,
          last_sync_at: null,
          last_sync_error: null,
          transcript_clean: null,
          transcript_json: null,
        },
      ],
    });

    mockCreateFromLlm.mockImplementation(async () => {
      const draftVersion = {
        id: "v1",
        history_entry_id: 150,
        version_number: 1,
        status: "draft" as const,
        source_type: "llm" as const,
        created_at: Date.now(),
        content: "Draft narrative v1",
        manual_modified: false,
        metadata_json: null,
      };

      versionDetails.set("v1", draftVersion);
      currentList = [
        {
          id: "v1",
          history_entry_id: 150,
          version_number: 1,
          status: "draft",
          source_type: "llm",
          created_at: draftVersion.created_at,
          manual_modified: false,
        },
      ];

      return { version_id: "v1" };
    });

    mockFinalizeVersion.mockImplementation(async () => {
      const finalVersion = {
        id: "v2",
        history_entry_id: 150,
        version_number: 2,
        status: "final" as const,
        source_type: "manual" as const,
        created_at: Date.now(),
        content: "Final narrative v2",
        manual_modified: true,
        metadata_json: null,
      };

      versionDetails.set("v2", finalVersion);
      currentList = [
        {
          id: "v2",
          history_entry_id: 150,
          version_number: 2,
          status: "final",
          source_type: "manual",
          created_at: finalVersion.created_at,
          manual_modified: true,
        },
        ...currentList,
      ];

      return { version_id: "v2" };
    });

    const { rerender } = render(
      <HistoryEntryComponent
        entry={{
          id: 150,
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
          qa_thread_id: "thread-150",
          qa_status: "captured",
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

    expect(screen.getByTestId("pipeline-node-record")).toHaveAttribute(
      "data-state",
      "active",
    );
    expect(screen.getByTestId("pipeline-node-review")).toHaveAttribute(
      "data-state",
      "idle",
    );
    expect(screen.getByTestId("pipeline-node-report")).toHaveAttribute(
      "data-state",
      "idle",
    );

    fireEvent.click(
      await screen.findByRole("button", { name: /ask follow-up questions/i }),
    );

    await waitFor(() => {
      expect(screen.getByTestId("pipeline-node-record")).toHaveAttribute(
        "data-state",
        "done",
      );
      expect(screen.getByTestId("pipeline-node-review")).toHaveAttribute(
        "data-state",
        "active",
      );
      expect(screen.getByTestId("pipeline-node-report")).toHaveAttribute(
        "data-state",
        "idle",
      );
    });

    fireEvent.click(
      await screen.findByRole("button", { name: /create draft/i }),
    );

    await waitFor(() => {
      expect(screen.getByTestId("pipeline-node-review")).toHaveAttribute(
        "data-state",
        "done",
      );
      expect(screen.getByTestId("pipeline-node-report")).toHaveAttribute(
        "data-state",
        "active",
      );
    });

    fireEvent.click(
      await screen.findByRole("button", {
        name: /settings\.history\.finalizeReport|finalize report/i,
      }),
    );

    await waitFor(() => {
      expect(screen.getByTestId("pipeline-node-report")).toHaveAttribute(
        "data-state",
        "done",
      );
    });

    rerender(
      <HistoryEntryComponent
        entry={{
          id: 150,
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
          qa_thread_id: "thread-150",
          qa_status: "captured",
          qa_current_question: null,
          qa_last_error: null,
          sync_status: "pending",
          sync_attempts: 0,
          last_sync_at: null,
          last_sync_error: null,
          transcript_clean: null,
          transcript_json: null,
        }}
        isExpanded={false}
        onSelect={vi.fn()}
        onCollapse={vi.fn()}
        showStatusIndicators={false}
        isRecordingActive={false}
        onCopyContent={vi.fn()}
        getAudioUrl={vi.fn().mockResolvedValue(null)}
        deleteAudio={vi.fn().mockResolvedValue(undefined)}
      />,
    );

    expect(screen.getByTestId("pipeline-node-record")).toHaveAttribute(
      "data-state",
      "done",
    );
    expect(screen.getByTestId("pipeline-node-review")).toHaveAttribute(
      "data-state",
      "done",
    );
    expect(screen.getByTestId("pipeline-node-report")).toHaveAttribute(
      "data-state",
      "done",
    );
  });

  it("creates a new selected version on update draft and preserves prior content", async () => {
    const versionsById = new Map<
      string,
      { id: string; status: "draft" | "final"; content: string }
    >([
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
          transcript_clean: null,
          transcript_json: null,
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
          transcript_clean: null,
          transcript_json: null,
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
      expect(
        screen.getByDisplayValue("Original officer draft"),
      ).toBeInTheDocument();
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

  it("shows report as done in collapsed view when a final version exists", async () => {
    mockListVersions.mockResolvedValue([
      {
        id: "final-v1",
        history_entry_id: 222,
        version_number: 1,
        status: "final",
        source_type: "manual",
        created_at: Date.now(),
        manual_modified: true,
      },
    ]);

    render(
      <HistoryEntryComponent
        entry={{
          id: 222,
          file_name: "sample.wav",
          timestamp: Date.now(),
          updated_at: Date.now(),
          archived_at: null,
          saved: false,
          title: "Entry",
          transcription_text: "Transcript",
          post_processed_text: null,
          post_process_prompt: null,
          draft_narrative: null,
          qa_thread_id: "thread-222",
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
        isExpanded={false}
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
      expect(screen.getByTestId("pipeline-node-report")).toHaveAttribute(
        "data-state",
        "done",
      );
    });
  });
});
