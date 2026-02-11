import { useEffect } from "react";
import { useNotesStore } from "@/stores/notesStore";

export const useNotes = () => {
  const notes = useNotesStore((state) => state.notes);
  const activeNote = useNotesStore((state) => state.activeNote);
  const activeNoteId = useNotesStore((state) => state.activeNoteId);
  const isLoading = useNotesStore((state) => state.isLoading);
  const saveState = useNotesStore((state) => state.saveState);
  const setSaveState = useNotesStore((state) => state.setSaveState);

  const initialize = useNotesStore((state) => state.initialize);
  const createNote = useNotesStore((state) => state.createNote);
  const selectNote = useNotesStore((state) => state.selectNote);
  const updateNote = useNotesStore((state) => state.updateNote);
  const deleteNote = useNotesStore((state) => state.deleteNote);
  const retryNoteSync = useNotesStore((state) => state.retryNoteSync);

  useEffect(() => {
    void initialize();
  }, [initialize]);

  return {
    notes,
    activeNote,
    activeNoteId,
    isLoading,
    saveState,
    setSaveState,
    createNote,
    selectNote,
    updateNote,
    deleteNote,
    retryNoteSync,
  };
};
