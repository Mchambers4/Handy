import React from "react";
import { ChevronRight, ChevronUp } from "lucide-react";

export type PipelineNodeState = "idle" | "active" | "done";

export interface PipelineNodeView {
  key: string;
  label: string;
  state: PipelineNodeState;
}

interface HistoryEntryHeaderProps {
  isExpanded: boolean;
  needsAttention: boolean;
  showStatusIndicators: boolean;
  syncStatusColorClass: string;
  syncStatusTitle: string;
  collapsedPrimaryTitle: string;
  hasGeneratedTitle: boolean;
  formattedDate: string;
  entryStateLabel: string;
  hasActivePipelineNode: boolean;
  pipelineNodes: PipelineNodeView[];
  attentionSublabel: string | null;
  onToggleExpanded: () => void;
}

const toPipelineGlyph = (state: PipelineNodeState) => {
  if (state === "done") {
    return "✓";
  }
  return state === "active" ? "●" : "○";
};

export const HistoryEntryHeader: React.FC<HistoryEntryHeaderProps> = ({
  isExpanded,
  needsAttention,
  showStatusIndicators,
  syncStatusColorClass,
  syncStatusTitle,
  collapsedPrimaryTitle,
  hasGeneratedTitle,
  formattedDate,
  entryStateLabel,
  hasActivePipelineNode,
  pipelineNodes,
  attentionSublabel,
  onToggleExpanded,
}) => (
  <button
    type="button"
    onClick={(event) => {
      event.stopPropagation();
      onToggleExpanded();
    }}
    aria-expanded={isExpanded}
    className={`relative w-full flex justify-between items-start gap-4 text-left rounded-md px-1 py-2 -mx-1 -my-2 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/30 transition-colors ${
      isExpanded ? "hover:bg-mid-gray/5" : ""
    }`}
  >
    {hasActivePipelineNode ? (
      <span className="recordings-pipeline-header-sweep" aria-hidden />
    ) : null}
    <div className="flex flex-col items-start gap-1">
      <>
        {!isExpanded ? (
          <div className="flex items-start justify-between gap-3 w-full">
            <div className="flex items-start gap-2 min-w-0">
              {showStatusIndicators ? (
                <>
                  <div
                    className={`w-2 h-2 rounded-full mt-1.5 ${syncStatusColorClass}`}
                    title={syncStatusTitle}
                  />
                </>
              ) : null}
              <div className="min-w-0">
                <p className="text-base font-semibold text-text/90 truncate">
                  {collapsedPrimaryTitle}
                </p>
                {hasGeneratedTitle ? (
                  <p className="text-xs text-text/60 mt-0.5 truncate">
                    {formattedDate}
                  </p>
                ) : null}
              </div>
            </div>
            <span
              className={`text-[10px] font-semibold tracking-[0.2em] uppercase mt-0.5 shrink-0 ${
                needsAttention ? "text-text/80" : "text-mid-gray/70"
              }`}
            >
              {entryStateLabel}
            </span>
          </div>
        ) : null}
        <div className="recordings-pipeline-wrap">
          <div
            className="recordings-pipeline"
            aria-label="Processing pipeline status"
          >
            {pipelineNodes.map((node) => (
              <div
                key={node.key}
                className="recordings-pipeline-node"
                data-testid={`pipeline-node-${node.key}`}
                data-state={node.state}
              >
                <span
                  className={`recordings-pipeline-led recordings-pipeline-led-${node.state}`}
                  aria-hidden
                >
                  {toPipelineGlyph(node.state)}
                </span>
                <span className="recordings-pipeline-label">{node.label}</span>
              </div>
            ))}
          </div>
        </div>
        {!isExpanded && attentionSublabel ? (
          <span className="text-xs text-text/60">{attentionSublabel}</span>
        ) : null}
      </>
    </div>
    <div className="ml-auto flex items-center text-xs font-medium text-text/60 self-start">
      {isExpanded ? (
        <ChevronUp width={14} height={14} className="opacity-100" />
      ) : (
        <ChevronRight
          width={14}
          height={14}
          className="opacity-0 transition-opacity duration-150 group-hover:opacity-100 group-focus-within:opacity-100"
        />
      )}
    </div>
  </button>
);
