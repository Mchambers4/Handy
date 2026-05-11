import React, { createRef } from "react";
import { act, render, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import {
  HistoryEntryComponent,
  type HistoryEntryActionsHandle,
} from "./HistorySettings";
import type { HistoryEntry } from "@/bindings";

const buildEntry = (): HistoryEntry => ({
  id: 1,
  file_name: "recording-1.wav",
  timestamp: 1700000000,
  updated_at: 1700000000,
  archived_at: null,
  saved: false,
  title: "Incident",
  transcription_text: "Transcript",
  post_processed_text: "Processed",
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
});

describe("HistoryEntryComponent archive action", () => {
  it("requires confirmation before archiving and then archives", async () => {
    const deleteAudio = vi.fn().mockResolvedValue(undefined);
    const actionsRef = createRef<HistoryEntryActionsHandle>();

    render(
      <HistoryEntryComponent
        ref={actionsRef}
        entry={buildEntry()}
        threadDetail={undefined}
        isExpanded={false}
        onSelect={() => {}}
        onCollapse={() => {}}
        showStatusIndicators={false}
        isRecordingActive={false}
        onCopyContent={() => {}}
        getAudioUrl={async () => null}
        deleteAudio={deleteAudio}
      />,
    );

    await act(async () => {
      actionsRef.current?.deleteEntry();
    });

    expect(deleteAudio).not.toHaveBeenCalled();

    await waitFor(() => {
      expect(actionsRef.current?.getDeleteArmed()).toBe(true);
    });

    await act(async () => {
      actionsRef.current?.deleteEntry();
    });

    await waitFor(() => {
      expect(deleteAudio).toHaveBeenCalledTimes(1);
      expect(deleteAudio).toHaveBeenCalledWith(1);
    });
  });
});
