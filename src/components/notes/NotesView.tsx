import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import NotesEditor from "@/components/notes/NotesEditor";
import NotesList from "@/components/notes/NotesList";
import { useNotes } from "@/hooks/useNotes";
import { useTranscriptTypeaheadProvider } from "@/hooks/useTranscriptTypeaheadProvider";
import type { Note } from "@/lib/types";
import type { TranscriptSuggestionEntry } from "@/lib/suggestions/fuseSuggestionProvider";

const AUTOSAVE_DEBOUNCE_MS = 400;
const TYPEAHEAD_NOTE_TITLE = "Typeahead Buffer (System)";

const buildTypeaheadBuffer = (entries: TranscriptSuggestionEntry[]): string => {
  const header = `Typeahead entries: ${entries.length}`;
  if (entries.length === 0) {
    return `${header}\n\n(no post-processed entries yet)`;
  }

  const body = entries
    .map((entry) => entry.text.trim())
    .filter((text) => text.length > 0)
    .join("\n\n");

  return `${header}\n\n${body}`;
};

const NotesView = () => {
  const { t } = useTranslation();
  const {
    notes,
    activeNote,
    activeNoteId,
    createNote,
    selectNote,
    deleteNote,
    updateNote,
    retryNoteSync,
    saveState,
    setSaveState,
    isLoading,
  } = useNotes();
  const {
    provider: suggestionProvider,
    transcriptCount,
    transcriptEntries,
  } = useTranscriptTypeaheadProvider();
  const [draftBody, setDraftBody] = useState("");

  const saveTimeoutRef = useRef<number | null>(null);
  const draftBodyRef = useRef("");
  const activeNoteRef = useRef<Note | null>(null);

  useEffect(() => {
    activeNoteRef.current = activeNote;
    if (activeNote) {
      setDraftBody(activeNote.body);
      draftBodyRef.current = activeNote.body;
    } else {
      setDraftBody("");
      draftBodyRef.current = "";
    }
  }, [activeNote?.id]);

  useEffect(() => {
    return () => {
      if (saveTimeoutRef.current) {
        window.clearTimeout(saveTimeoutRef.current);
      }
    };
  }, []);

  useEffect(() => {
    if (isLoading) {
      return;
    }

    const nextBody = buildTypeaheadBuffer(transcriptEntries);
    const matches = notes.filter((note) => note.title === TYPEAHEAD_NOTE_TITLE);

    if (matches.length > 0) {
      const sorted = [...matches].sort(
        (a, b) =>
          new Date(b.updated_at).getTime() - new Date(a.updated_at).getTime(),
      );
      const primary = sorted[0];

      if (primary.body !== nextBody) {
        void updateNote(primary.id, nextBody, primary.title);
      }

      for (const duplicate of sorted.slice(1)) {
        void deleteNote(duplicate.id);
      }

      return;
    }

    void createNote(nextBody, TYPEAHEAD_NOTE_TITLE);
  }, [createNote, deleteNote, isLoading, notes, transcriptEntries, updateNote]);

  const saveNote = async (note: Note, body: string) => {
    if (body === note.body) {
      return;
    }

    setSaveState({
      noteId: note.id,
      status: "saving",
      lastSavedAt: saveState.lastSavedAt,
      lastError: null,
    });

    const updated = await updateNote(note.id, body, note.title ?? null);
    if (updated) {
      setSaveState({
        noteId: updated.id,
        status: "idle",
        lastSavedAt: updated.updated_at,
        lastError: null,
      });
      activeNoteRef.current = updated;
    } else {
      setSaveState({
        noteId: note.id,
        status: "error",
        lastSavedAt: saveState.lastSavedAt,
        lastError: t("notes.saveFailed"),
      });
    }
  };

  const scheduleSave = (nextBody: string) => {
    setDraftBody(nextBody);
    draftBodyRef.current = nextBody;

    if (saveTimeoutRef.current) {
      window.clearTimeout(saveTimeoutRef.current);
    }

    saveTimeoutRef.current = window.setTimeout(() => {
      const note = activeNoteRef.current;
      if (!note) {
        return;
      }
      void saveNote(note, draftBodyRef.current);
    }, AUTOSAVE_DEBOUNCE_MS);
  };

  const handleBlur = () => {
    if (saveTimeoutRef.current) {
      window.clearTimeout(saveTimeoutRef.current);
      saveTimeoutRef.current = null;
    }

    const note = activeNoteRef.current;
    if (!note) {
      return;
    }

    void saveNote(note, draftBodyRef.current);
  };

  const handleSelect = async (id: string) => {
    if (id === activeNoteId) {
      return;
    }

    if (saveTimeoutRef.current) {
      window.clearTimeout(saveTimeoutRef.current);
      saveTimeoutRef.current = null;
    }

    const note = activeNoteRef.current;
    if (note) {
      await saveNote(note, draftBodyRef.current);
    }

    await selectNote(id);
  };

  const handleCreate = async () => {
    const note = await createNote("");
    if (note) {
      setDraftBody(note.body);
      draftBodyRef.current = note.body;
    }
  };

  if (!activeNote) {
    return (
      <div className="flex h-full w-full bg-background text-text">
        <NotesList
          notes={notes}
          activeNoteId={activeNoteId}
          onCreate={handleCreate}
          onSelect={handleSelect}
          onDelete={deleteNote}
          onRetrySync={retryNoteSync}
        />
        <div className="flex flex-1 flex-col items-center justify-center gap-4">
          <p className="text-lg font-semibold">{t("notes.empty")}</p>
          <button
            type="button"
            className="rounded-md border border-mid-gray/20 bg-background px-4 py-2 text-sm font-semibold text-text transition hover:bg-mid-gray/10"
            onClick={handleCreate}
          >
            {t("notes.newNote")}
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="flex h-full w-full bg-background text-text">
      <NotesList
        notes={notes}
        activeNoteId={activeNoteId}
        onCreate={handleCreate}
        onSelect={handleSelect}
        onDelete={deleteNote}
        onRetrySync={retryNoteSync}
      />
      <div className="flex flex-1 flex-col">
        <div className="flex items-center justify-between px-6 py-3 text-xs uppercase tracking-[0.2em] text-mid-gray">
          <span>{t("notes.localNotes")}</span>
          {import.meta.env.DEV ? (
            <button
              type="button"
              className="normal-case tracking-normal text-[10px] text-mid-gray/80 transition hover:text-text"
              title={t("notes.typeaheadCopyTitle")}
              onClick={() => {
                void navigator.clipboard.writeText(
                  JSON.stringify(transcriptEntries, null, 2),
                );
              }}
            >
              {t("notes.typeaheadIndex", { count: transcriptCount })}
            </button>
          ) : null}
        </div>
        <div className="flex-1">
          <NotesEditor
            value={draftBody}
            onChange={scheduleSave}
            onBlur={handleBlur}
            className="h-full"
            suggestionProvider={suggestionProvider}
          />
        </div>
      </div>
    </div>
  );
};

export default NotesView;
