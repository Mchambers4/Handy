import type { HistoryEntry } from "@/bindings";
import type { RecordingsQueueGroups } from "./recordingsQueue";

export type HistoryQueueGroupKey = keyof RecordingsQueueGroups;

export interface HistoryQueueGroupLabels {
  needsAttention: string;
  analyzing: string;
  readyForReview: string;
  archived: string;
}

export interface HistoryQueueGroupRuntime {
  key: HistoryQueueGroupKey;
  label: string;
  entries: HistoryEntry[];
}
