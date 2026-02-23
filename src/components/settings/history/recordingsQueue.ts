import type { HistoryEntry } from "@/bindings";

export interface RecordingsQueueGroups {
  needsAttention: HistoryEntry[];
  analyzing: HistoryEntry[];
  readyForReview: HistoryEntry[];
  archived: HistoryEntry[];
}

const hasUnansweredQuestion = (entry: HistoryEntry) =>
  Boolean(entry.qa_thread_id && entry.qa_status === "needs_answer");

const isManualIdleCaptured = (
  entry: HistoryEntry,
  autoAiPipelineEnabled: boolean,
) =>
  !autoAiPipelineEnabled
  && entry.qa_status === "captured"
  && !entry.qa_current_question;

const isAnalyzing = (
  entry: HistoryEntry,
  autoAiPipelineEnabled: boolean,
) => {
  if (isManualIdleCaptured(entry, autoAiPipelineEnabled)) {
    return false;
  }

  return entry.qa_status === "captured" || entry.qa_status === "ready_for_final";
};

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
  autoAiPipelineEnabled = true,
): RecordingsQueueGroups => {
  const needsAttention = entries.filter(hasUnansweredQuestion);
  const analyzing = entries.filter(
    (entry) =>
      !hasUnansweredQuestion(entry)
      && isAnalyzing(entry, autoAiPipelineEnabled),
  );
  const readyForReview = entries.filter(
    (entry) =>
      !hasUnansweredQuestion(entry)
      && !isAnalyzing(entry, autoAiPipelineEnabled),
  );

  return {
    needsAttention,
    analyzing,
    readyForReview,
    archived: [],
  };
};
