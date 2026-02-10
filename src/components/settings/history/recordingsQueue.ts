import type { HistoryEntry } from "@/bindings";

export interface RecordingsQueueGroups {
  needsAttention: HistoryEntry[];
  readyForReview: HistoryEntry[];
  archived: HistoryEntry[];
}

const hasUnansweredQuestion = (entry: HistoryEntry) =>
  Boolean(entry.qa_thread_id && entry.qa_status === "needs_answer");

export const getHeroEntry = (entries: HistoryEntry[]) => {
  const needsAttention = entries.filter(hasUnansweredQuestion);
  if (needsAttention.length === 0) {
    return null;
  }

  return needsAttention.reduce((oldest, entry) =>
    entry.timestamp < oldest.timestamp ? entry : oldest,
  );
};

export const groupRecordings = (
  entries: HistoryEntry[],
): RecordingsQueueGroups => {
  const needsAttention = entries.filter(hasUnansweredQuestion);
  const readyForReview = entries.filter((entry) => !hasUnansweredQuestion(entry));

  return {
    needsAttention,
    readyForReview,
    archived: [],
  };
};
