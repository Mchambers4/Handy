import type {
  LocalLlmHelloResponse as LocalLlmHelloResponseDto,
  Note as NoteDto,
  QaEntry as QaEntryDto,
  QaThreadDetail as QaThreadDetailDto,
  QaThreadStatus as QaThreadStatusDto,
  QaThreadSummary as QaThreadSummaryDto,
  StartQaAnswerRecordingResponse as StartQaAnswerRecordingResponseDto,
} from "@/bindings";

export type Note = NoteDto;
export type LocalLlmHelloResponse = LocalLlmHelloResponseDto;
export type QaEntry = QaEntryDto;
export type QaThreadDetail = QaThreadDetailDto;
export type QaThreadStatus = QaThreadStatusDto;
export type QaThreadSummary = QaThreadSummaryDto;
export type StartQaAnswerRecordingResponse = StartQaAnswerRecordingResponseDto;

export type SaveStatus = "idle" | "saving" | "error";

export interface SaveState {
  noteId: string | null;
  status: SaveStatus;
  lastSavedAt: string | null;
  lastError: string | null;
}
