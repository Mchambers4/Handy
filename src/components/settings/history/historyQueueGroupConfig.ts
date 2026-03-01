import type {
  HistoryQueueGroupKey,
  HistoryQueueGroupLabels,
} from "./historyViewTypes";

export const HISTORY_QUEUE_GROUP_ORDER: readonly HistoryQueueGroupKey[] = [
  "needsAttention",
  "analyzing",
  "readyForReview",
  "archived",
];

export const getHistoryQueueGroupLabel = (
  key: HistoryQueueGroupKey,
  labels: HistoryQueueGroupLabels,
): string => labels[key];
