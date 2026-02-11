import type { HistoryEntry } from "@/bindings";

export interface RecordingsQueueGroups {
  needsAttention: HistoryEntry[];
  analyzing: HistoryEntry[];
  readyForReview: HistoryEntry[];
  archived: HistoryEntry[];
}

const hasUnansweredQuestion = (entry: HistoryEntry) =>
  Boolean(entry.qa_thread_id && entry.qa_status === "needs_answer");

const isAnalyzing = (entry: HistoryEntry) =>
  entry.qa_status === "captured" || entry.qa_status === "ready_for_final";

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
  const analyzing = entries.filter(
    (entry) => !hasUnansweredQuestion(entry) && isAnalyzing(entry),
  );
  const readyForReview = entries.filter(
    (entry) => !hasUnansweredQuestion(entry) && !isAnalyzing(entry),
  );

  return {
    needsAttention,
    analyzing,
    readyForReview,
    archived: [],
  };
};
