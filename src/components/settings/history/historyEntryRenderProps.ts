import type { HistoryEntry, QaThreadDetail } from "@/bindings";

export interface HistoryEntryRenderProps {
  activeRecordingId: number | null;
  isInterviewMode: boolean;
  isHeroArmed: boolean;
  armedThreadId: string | null;
  isRecordingActive: boolean;
  showStatusIndicators: boolean;
  qaThreadDetails: Record<string, QaThreadDetail>;
  onSelectEntry: (entryId: number) => void;
  onCollapseEntry: () => void;
  onCopyContent: (text: string) => void;
  getAudioUrl: (fileName: string) => Promise<string | null>;
  deleteAudio: (id: number) => Promise<void>;
  onArmQuestion: (threadId: string) => void;
  onCancelQuestionArm: () => void;
  answerHotkeyInstruction: string;
  questionArmError: string | null;
}

export const isEntryQuestionArmActive = (
  entry: HistoryEntry,
  props: Pick<
    HistoryEntryRenderProps,
    "isInterviewMode" | "isHeroArmed" | "armedThreadId"
  >,
) =>
  !props.isInterviewMode &&
  props.isHeroArmed &&
  props.armedThreadId === entry.qa_thread_id;
