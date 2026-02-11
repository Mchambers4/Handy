import { useRef, useState } from "react";
import { RefreshCcw, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { Note } from "@/lib/types";

interface NotesListProps {
  notes: Note[];
  activeNoteId: string | null;
  onSelect: (id: string) => void;
  onCreate: () => void;
  onDelete: (id: string) => void;
  onRetrySync: (id: string) => void;
}

const NotesList = ({
  notes,
  activeNoteId,
  onSelect,
  onCreate,
  onDelete,
  onRetrySync,
}: NotesListProps) => {
  const { t } = useTranslation();
  const [armedNoteId, setArmedNoteId] = useState<string | null>(null);
  const deleteArmTimerRef = useRef<number | null>(null);

  const getNoteTitle = (note: Note) => {
    const title = note.title?.trim();
    if (title) {
      return title;
    }

    const firstLine = note.body.trim().split("\n")[0];
    return firstLine.length > 0 ? firstLine : t("notes.untitled");
  };

  const getSyncStatusClass = (status: string) => {
    switch (status) {
      case "synced":
        return "bg-emerald-500";
      case "failed":
        return "bg-red-500";
      case "pending":
        return "bg-amber-400";
      default:
        return "bg-mid-gray/40";
    }
  };

  const handleDeleteClick = (noteId: string) => {
    if (armedNoteId !== noteId) {
      setArmedNoteId(noteId);
      if (deleteArmTimerRef.current) {
        window.clearTimeout(deleteArmTimerRef.current);
      }
      deleteArmTimerRef.current = window.setTimeout(() => {
        setArmedNoteId(null);
        deleteArmTimerRef.current = null;
      }, 2500);
      return;
    }

    onDelete(noteId);
    setArmedNoteId(null);
    if (deleteArmTimerRef.current) {
      window.clearTimeout(deleteArmTimerRef.current);
      deleteArmTimerRef.current = null;
    }
  };

  return (
    <div className="flex h-full w-64 flex-col border-r border-mid-gray/20 bg-background text-text">
      <div className="flex items-center justify-between px-4 py-3">
        <span className="text-xs uppercase tracking-[0.2em] text-mid-gray">
          {t("notes.listTitle")}
        </span>
        <button
          type="button"
          className="rounded-md border border-mid-gray/20 bg-background px-3 py-1 text-xs font-semibold text-text transition hover:bg-mid-gray/10"
          onClick={onCreate}
        >
          {t("notes.newNote")}
        </button>
      </div>
      <div className="flex-1 overflow-y-auto">
        {notes.map((note) => {
          const isActive = note.id === activeNoteId;
          const isArmed = note.id === armedNoteId;
          const isFailed = note.sync_status === "failed";
          return (
            <div
              key={note.id}
              className={`group flex cursor-pointer items-center justify-between gap-2 px-4 py-3 text-sm transition ${
                isActive ? "bg-mid-gray/10" : "hover:bg-mid-gray/10"
              }`}
              onClick={() => onSelect(note.id)}
            >
              <div className="flex min-w-0 flex-1 items-center gap-2">
                <span
                  className={`h-2 w-2 rounded-full ${getSyncStatusClass(note.sync_status)}`}
                  aria-hidden="true"
                />
                <span className="truncate font-medium">
                  {getNoteTitle(note)}
                </span>
              </div>
              <div className="flex items-center gap-1">
                {isFailed && (
                  <button
                    type="button"
                    className="rounded p-1 text-mid-gray transition hover:text-text"
                    onClick={(event) => {
                      event.stopPropagation();
                      onRetrySync(note.id);
                    }}
                    aria-label={t("common.reset")}
                  >
                    <RefreshCcw size={14} />
                  </button>
                )}
                <button
                  type="button"
                  className={`rounded p-1 transition ${
                    isArmed ? "text-text" : "text-mid-gray hover:text-text"
                  }`}
                  onClick={(event) => {
                    event.stopPropagation();
                    handleDeleteClick(note.id);
                  }}
                  aria-label={t("notes.delete")}
                >
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};

export default NotesList;
