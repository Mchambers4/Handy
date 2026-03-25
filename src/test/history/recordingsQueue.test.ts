import { describe, expect, it } from "vitest";
import type { HistoryEntry, QaThreadDetail } from "@/bindings";
import { groupRecordings } from "@/components/settings/history/recordingsQueue";

const createEntry = (
  id: number,
  overrides: Partial<HistoryEntry> = {},
): HistoryEntry => ({
  id,
  file_name: `entry-${id}.wav`,
  timestamp: 1000 + id,
  updated_at: 1000 + id,
  archived_at: null,
  saved: false,
  title: `Entry ${id}`,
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
  ...overrides,
});

const createThreadDetail = (
  threadId: string,
  status: QaThreadDetail["status"],
): QaThreadDetail => ({
  thread_id: threadId,
  transcript_id: 1,
  status,
  step_index: 0,
  current_question: null,
  draft_narrative: null,
  last_error: null,
  qa_entries: [],
  pending_questions: [],
});

describe("recordingsQueue", () => {
  it("classifies entries with qa_current_question as needs attention", () => {
    const entries: HistoryEntry[] = [
      createEntry(1, {
        qa_thread_id: "thread-1",
        qa_status: "captured",
        qa_current_question: "What direction was travel?",
      }),
      createEntry(2),
    ];

    const groups = groupRecordings(entries, true, {});

    expect(groups.needsAttention.map((entry) => entry.id)).toEqual([1]);
    expect(groups.readyForReview.map((entry) => entry.id)).toEqual([2]);
  });

  it("classifies entries with unanswered pending_questions as needs attention", () => {
    const entries: HistoryEntry[] = [
      createEntry(3, {
        qa_thread_id: "thread-3",
        qa_status: "draft_ready",
        qa_current_question: null,
      }),
      createEntry(4),
    ];

    const threadDetail = createThreadDetail("thread-3", "needs_answer");
    threadDetail.pending_questions = [
      {
        id: 1,
        thread_id: "thread-3",
        field: "travel_direction",
        question: "What direction was travel?",
        status: "unanswered",
        order_index: 0,
        created_at: new Date().toISOString(),
        answered_at: null,
      },
    ];

    const groups = groupRecordings(entries, true, {
      "thread-3": threadDetail,
    });

    expect(groups.needsAttention.map((entry) => entry.id)).toEqual([3]);
    expect(groups.readyForReview.map((entry) => entry.id)).toEqual([4]);
  });
});
