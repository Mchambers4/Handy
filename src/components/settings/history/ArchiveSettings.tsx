import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { commands, type HistoryEntry } from "@/bindings";
import { formatDateTime } from "@/utils/dateFormat";

type ArchivePage = {
  items: HistoryEntry[];
  offset: number;
  limit: number;
  has_previous: boolean;
  has_next: boolean;
};

const PAGE_SIZE = 50;

export const ArchiveSettings: React.FC = () => {
  const { t, i18n } = useTranslation();
  const [query, setQuery] = useState("");
  const [page, setPage] = useState<ArchivePage>({
    items: [],
    offset: 0,
    limit: PAGE_SIZE,
    has_previous: false,
    has_next: false,
  });
  const [loading, setLoading] = useState(true);

  const loadArchived = useCallback(
    async (offset: number, search: string) => {
      setLoading(true);
      try {
        const result = await commands.listArchivedHistoryEntries({
          limit: PAGE_SIZE,
          offset,
          query: search.trim().length > 0 ? search : null,
          date_from: null,
          date_to: null,
        });

        if (result.status === "ok") {
          setPage(result.data);
        }
      } catch (error) {
        console.error("Failed to load archived entries:", error);
      } finally {
        setLoading(false);
      }
    },
    [],
  );

  useEffect(() => {
    void loadArchived(0, query);
  }, [loadArchived, query]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    void (async () => {
      unlisten = await listen("history-updated", () => {
        void loadArchived(page.offset, query);
      });
    })();

    return () => {
      if (unlisten) {
        unlisten();
      }
    };
  }, [loadArchived, page.offset, query]);

  const onUnarchive = useCallback(
    async (id: number) => {
      try {
        const result = await commands.unarchiveHistoryEntry(id);
        if (result.status === "ok") {
          await loadArchived(page.offset, query);
        }
      } catch (error) {
        console.error("Failed to unarchive entry:", error);
      }
    },
    [loadArchived, page.offset, query],
  );

  const onPrev = useCallback(() => {
    const nextOffset = Math.max(0, page.offset - PAGE_SIZE);
    void loadArchived(nextOffset, query);
  }, [loadArchived, page.offset, query]);

  const onNext = useCallback(() => {
    if (!page.has_next) {
      return;
    }
    void loadArchived(page.offset + PAGE_SIZE, query);
  }, [loadArchived, page.has_next, page.offset, query]);

  const rows = useMemo(() => page.items, [page.items]);

  return (
    <div className="w-full h-full flex flex-col gap-3 p-4 overflow-hidden">
      <div className="flex items-center justify-between gap-3">
        <h2 className="text-lg font-semibold text-text">
          {t("settings.archive.title", "Archive")}
        </h2>
        <input
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder={t("settings.archive.search", "Search archived transcripts")}
          className="w-72 rounded-md border border-mid-gray/20 bg-background px-3 py-2 text-sm text-text focus:outline-none focus:ring-2 focus:ring-logo-primary/40"
        />
      </div>

      {loading && rows.length === 0 ? (
        <div className="flex-1 flex items-center justify-center text-text/70">
          {t("settings.archive.loading", "Loading archive...")}
        </div>
      ) : rows.length === 0 ? (
        <div className="flex-1 flex flex-col items-center justify-center gap-3 text-text/70">
          <p>{t("settings.archive.empty", "No archived transcripts yet.")}</p>
          <p className="text-xs text-text/60">
            {t("settings.archive.emptyHint", "Archive items from Recordings to see them here.")}
          </p>
        </div>
      ) : (
        <div className="flex-1 overflow-auto rounded-md border border-mid-gray/20">
          {rows.map((entry) => {
            const primary =
              entry.title?.trim() ||
              entry.transcription_text?.split("\n")[0]?.trim() ||
              formatDateTime(String(entry.timestamp), i18n.language);
            const secondary =
              entry.transcription_text?.trim() ||
              formatDateTime(String(entry.archived_at ?? entry.timestamp), i18n.language);

            return (
              <div
                key={entry.id}
                className="flex items-center justify-between gap-3 px-4 py-3 border-b last:border-b-0 border-mid-gray/10"
              >
                <div className="min-w-0">
                  <div className="text-sm font-medium text-text truncate">{primary}</div>
                  <div className="text-xs text-text/70 truncate">
                    {secondary}
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() => void onUnarchive(entry.id)}
                  className="rounded-md border border-mid-gray/20 px-3 py-1.5 text-xs font-medium text-text hover:bg-mid-gray/10"
                >
                  {t("settings.archive.unarchive", "Unarchive")}
                </button>
              </div>
            );
          })}
        </div>
      )}

      <div className="flex items-center justify-end gap-2">
        <button
          type="button"
          onClick={onPrev}
          disabled={!page.has_previous || loading}
          className="rounded-md border border-mid-gray/20 px-3 py-1.5 text-xs font-medium text-text disabled:opacity-50"
        >
          {t("settings.archive.previous", "Previous")}
        </button>
        <button
          type="button"
          onClick={onNext}
          disabled={!page.has_next || loading}
          className="rounded-md border border-mid-gray/20 px-3 py-1.5 text-xs font-medium text-text disabled:opacity-50"
        >
          {t("settings.archive.next", "Next")}
        </button>
      </div>
    </div>
  );
};
