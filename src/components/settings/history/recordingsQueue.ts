import type { HistoryEntry, QaThreadDetail } from "@/bindings";

export interface RecordingsQueueGroups {
  needsAttention: HistoryEntry[];
  analyzing: HistoryEntry[];
  readyForReview: HistoryEntry[];
  archived: HistoryEntry[];
}

const hasUnansweredQuestion = (
  entry: HistoryEntry,
  threadDetail?: QaThreadDetail,
) => {
  if (!entry.qa_thread_id) {
    return false;
  }

  if (threadDetail?.pending_questions?.length) {
    return threadDetail.pending_questions.some(
      (pending) => pending.status !== "answered",
    );
  }

  return (
    Boolean(entry.qa_current_question) || entry.qa_status === "needs_answer"
  );
};

const isManualIdleCaptured = (
  entry: HistoryEntry,
  autoAiPipelineEnabled: boolean,
) =>
  !autoAiPipelineEnabled &&
  entry.qa_status === "captured" &&
  !entry.qa_current_question;

const isAnalyzing = (entry: HistoryEntry, autoAiPipelineEnabled: boolean) => {
  if (isManualIdleCaptured(entry, autoAiPipelineEnabled)) {
    return false;
  }

  return (
    entry.qa_status === "captured" || entry.qa_status === "ready_for_final"
  );
};

export const getHeroEntry = (
  entries: HistoryEntry[],
  qaThreadDetails: Record<string, QaThreadDetail> = {},
) => {
  const needsAttention = entries.filter((entry) => {
    const detail = entry.qa_thread_id
      ? qaThreadDetails[entry.qa_thread_id]
      : undefined;
    return hasUnansweredQuestion(entry, detail);
  });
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
  qaThreadDetails: Record<string, QaThreadDetail> = {},
): RecordingsQueueGroups => {
  const hasEntryUnansweredQuestion = (entry: HistoryEntry) => {
    const detail = entry.qa_thread_id
      ? qaThreadDetails[entry.qa_thread_id]
      : undefined;
    return hasUnansweredQuestion(entry, detail);
  };

  const needsAttention = entries.filter(hasEntryUnansweredQuestion);
  const analyzing = entries.filter(
    (entry) =>
      !hasEntryUnansweredQuestion(entry) &&
      isAnalyzing(entry, autoAiPipelineEnabled),
  );
  const readyForReview = entries.filter(
    (entry) =>
      !hasEntryUnansweredQuestion(entry) &&
      !isAnalyzing(entry, autoAiPipelineEnabled),
  );

  return {
    needsAttention,
    analyzing,
    readyForReview,
    archived: [],
  };
};
