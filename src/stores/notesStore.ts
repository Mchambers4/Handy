import { create } from "zustand";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { commands } from "@/bindings";
import type { Note, SaveState } from "@/lib/types";

interface NotesStore {
  notes: Note[];
  activeNoteId: string | null;
  activeNote: Note | null;
  isLoading: boolean;
  saveState: SaveState;

  initialize: () => Promise<void>;
  loadNotes: () => Promise<void>;
  createNote: (body?: string, title?: string | null) => Promise<Note | null>;
  selectNote: (id: string) => Promise<void>;
  updateNote: (
    id: string,
    body: string,
    title?: string | null,
  ) => Promise<Note | null>;
  deleteNote: (id: string) => Promise<void>;
  retryNoteSync: (id: string) => Promise<void>;

  setNotes: (notes: Note[]) => void;
  setActiveNote: (note: Note | null) => void;
  setSaveState: (saveState: SaveState) => void;
}

const defaultSaveState: SaveState = {
  noteId: null,
  status: "idle",
  lastSavedAt: null,
  lastError: null,
};

const getActiveNote = (notes: Note[], activeNoteId: string | null) =>
  notes.find((note) => note.id === activeNoteId) ?? null;

let notesSyncUnlisten: UnlistenFn | null = null;

export const useNotesStore = create<NotesStore>((set, get) => ({
  notes: [],
  activeNoteId: null,
  activeNote: null,
  isLoading: false,
  saveState: defaultSaveState,

  setNotes: (notes) =>
    set((state) => ({
      notes,
      activeNote: getActiveNote(notes, state.activeNoteId),
    })),
  setActiveNote: (note) =>
    set({
      activeNoteId: note?.id ?? null,
      activeNote: note,
    }),
  setSaveState: (saveState) => set({ saveState }),

  initialize: async () => {
    set({ isLoading: true });
    await get().loadNotes();

    if (!notesSyncUnlisten) {
      notesSyncUnlisten = await listen<string>("notes-sync-updated", () => {
        void get().loadNotes();
      });
    }

    set({ isLoading: false });
  },

  loadNotes: async () => {
    const result = await commands.listNotes();
    if (result.status === "ok") {
      const notes = result.data;
      const currentActiveId = get().activeNoteId;
      const nextActive =
        getActiveNote(notes, currentActiveId) ?? (notes[0] ?? null);

      set({
        notes,
        activeNoteId: nextActive?.id ?? null,
        activeNote: nextActive,
      });
    } else {
      console.error("Failed to load notes:", result.error);
    }
  },

  createNote: async (body = "", title = null) => {
    const result = await commands.createNote(body, title);
    if (result.status === "ok") {
      const notes = [result.data, ...get().notes];
      set({
        notes,
        activeNoteId: result.data.id,
        activeNote: result.data,
      });
      return result.data;
    }
    console.error("Failed to create note:", result.error);
    return null;
  },

  selectNote: async (id) => {
    const note = get().notes.find((item) => item.id === id) ?? null;
    if (note) {
      set({ activeNoteId: id, activeNote: note });
      return;
    }

    const result = await commands.getNote(id);
    if (result.status === "ok") {
      const notes = [result.data, ...get().notes];
      set({ notes, activeNoteId: id, activeNote: result.data });
    } else {
      console.error("Failed to fetch note:", result.error);
    }
  },

  updateNote: async (id, body, title = null) => {
    const result = await commands.updateNote(id, body, title);
    if (result.status === "ok") {
      const nextNotes = [
        result.data,
        ...get().notes.filter((note) => note.id !== id),
      ];
      set({
        notes: nextNotes,
        activeNoteId: id,
        activeNote: result.data,
      });
      return result.data;
    }
    console.error("Failed to update note:", result.error);
    return null;
  },

  deleteNote: async (id) => {
    const result = await commands.deleteNote(id);
    if (result.status === "ok") {
      const notes = get().notes.filter((note) => note.id !== id);
      const nextActive = getActiveNote(notes, get().activeNoteId) ??
        (notes[0] ?? null);

      set({
        notes,
        activeNoteId: nextActive?.id ?? null,
        activeNote: nextActive,
      });
      return;
    }
    console.error("Failed to delete note:", result.error);
  },

  retryNoteSync: async (id) => {
    const result = await commands.retryNoteSync(id);
    if (result.status === "ok") {
      await get().loadNotes();
      return;
    }
    console.error("Failed to retry note sync:", result.error);
  },
}));
