import type {
  LocalLlmHelloResponse as LocalLlmHelloResponseDto,
  Note as NoteDto,
} from "@/bindings";

export type Note = NoteDto;
export type LocalLlmHelloResponse = LocalLlmHelloResponseDto;

export type SaveStatus = "idle" | "saving" | "error";

export interface SaveState {
  noteId: string | null;
  status: SaveStatus;
  lastSavedAt: string | null;
  lastError: string | null;
}
