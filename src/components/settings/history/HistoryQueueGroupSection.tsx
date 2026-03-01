import React from "react";
import type { HistoryEntry } from "@/bindings";

interface HistoryQueueGroupSectionProps {
  label: string;
  entries: HistoryEntry[];
  renderEntry: (entry: HistoryEntry) => React.ReactNode;
}

export const HistoryQueueGroupSection: React.FC<
  HistoryQueueGroupSectionProps
> = ({ label, entries, renderEntry }) => {
  if (entries.length === 0) {
    return null;
  }

  return (
    <div className="recordings-queue-group space-y-3">
      <div className="recordings-queue-header px-1 text-[11px] font-semibold tracking-[0.2em] text-mid-gray uppercase">
        {label}
      </div>
      <div className="space-y-4">{entries.map(renderEntry)}</div>
    </div>
  );
};
