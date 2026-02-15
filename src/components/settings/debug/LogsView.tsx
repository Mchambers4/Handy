import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useDebugLogs } from "@/hooks/useDebugLogs";

const formatTimestamp = (timestamp: number, locale: string) =>
  new Date(timestamp).toLocaleString(locale, {
    hour12: false,
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });

const formatTagLabel = (tag: string, t: (key: string) => string) => {
  if (tag === "uncategorized") {
    return t("settings.logs.tags.uncategorized");
  }

  return tag;
};

export const LogsView: React.FC = () => {
  const { t, i18n } = useTranslation();
  const {
    events,
    filteredEvents,
    availableSeverities,
    availableTags,
    selectedSeverities,
    selectedTags,
    setSelectedSeverities,
    setSelectedTags,
    resetFilters,
    isLoading,
    droppedCount,
  } = useDebugLogs();
  const feedRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!feedRef.current) {
      return;
    }

    feedRef.current.scrollTop = feedRef.current.scrollHeight;
  }, [filteredEvents]);

  const toggleSeverity = (severity: string) => {
    if (!availableSeverities.includes(severity as any)) {
      return;
    }

    if (selectedSeverities.includes(severity as any)) {
      setSelectedSeverities(
        selectedSeverities.filter((value) => value !== severity),
      );
      return;
    }

    setSelectedSeverities([...selectedSeverities, severity as any]);
  };

  const toggleTag = (tag: string) => {
    if (selectedTags.includes(tag)) {
      setSelectedTags(selectedTags.filter((value) => value !== tag));
      return;
    }

    setSelectedTags([...selectedTags, tag]);
  };

  const hasActiveFilters =
    selectedSeverities.length > 0 || selectedTags.length > 0;
  const hasNoMatches = !isLoading && events.length > 0 && filteredEvents.length === 0;

  return (
    <div className="max-w-5xl w-full mx-auto space-y-3">
      <div className="flex items-center justify-between">
        <h2 className="text-lg font-semibold text-text">{t("settings.logs.title")}</h2>
        <span className="text-xs text-text/60">
          {t("settings.logs.dropped", { count: droppedCount })}
        </span>
      </div>

      <div className="rounded-md border border-mid-gray/20 bg-background p-3 space-y-3">
        <div className="flex flex-wrap items-center gap-2">
          <span className="text-xs text-text/70">
            {t("settings.logs.filters.severity")}
          </span>
          {availableSeverities.map((severity) => {
            const active = selectedSeverities.includes(severity);
            return (
              <button
                key={severity}
                type="button"
                onClick={() => toggleSeverity(severity)}
                className={`rounded-md border px-2 py-1 text-xs uppercase ${
                  active
                    ? "border-logo-primary/60 bg-logo-primary/10 text-text"
                    : "border-mid-gray/20 text-text/70"
                }`}
              >
                {severity}
              </button>
            );
          })}
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <span className="text-xs text-text/70">{t("settings.logs.filters.tag")}</span>
          {availableTags.map((tag) => {
            const active = selectedTags.includes(tag);
            return (
              <button
                key={tag}
                type="button"
                onClick={() => toggleTag(tag)}
                className={`rounded-md border px-2 py-1 text-xs ${
                  active
                    ? "border-logo-primary/60 bg-logo-primary/10 text-text"
                    : "border-mid-gray/20 text-text/70"
                }`}
              >
                {formatTagLabel(tag, t)}
              </button>
            );
          })}
        </div>

        <div className="flex items-center justify-between">
          <span className="text-xs text-text/60">
            {t("settings.logs.filters.results", {
              shown: filteredEvents.length,
              total: events.length,
            })}
          </span>
          <button
            type="button"
            disabled={!hasActiveFilters}
            onClick={resetFilters}
            className="rounded-md border border-mid-gray/20 px-2 py-1 text-xs text-text disabled:opacity-50"
          >
            {t("settings.logs.filters.reset")}
          </button>
        </div>
      </div>

      <div
        ref={feedRef}
        className="h-[60vh] overflow-y-auto rounded-md border border-mid-gray/20 bg-background"
      >
        {isLoading ? (
          <div className="h-full flex items-center justify-center text-sm text-text/70">
            {t("settings.logs.loading")}
          </div>
        ) : events.length === 0 ? (
          <div className="h-full flex items-center justify-center text-sm text-text/70">
            {t("settings.logs.empty")}
          </div>
        ) : hasNoMatches ? (
          <div className="h-full flex flex-col items-center justify-center gap-2 text-sm text-text/70">
            <div>{t("settings.logs.noMatches")}</div>
            <button
              type="button"
              onClick={resetFilters}
              className="rounded-md border border-mid-gray/20 px-3 py-1 text-xs text-text"
            >
              {t("settings.logs.filters.reset")}
            </button>
          </div>
        ) : (
          <div className="divide-y divide-mid-gray/10">
            {filteredEvents.map((event) => (
              <div key={event.id} className="px-3 py-2 font-mono text-xs text-text">
                <div className="flex items-center gap-2 text-text/70 mb-1">
                  <span>{formatTimestamp(event.timestamp, i18n.language)}</span>
                  <span className="uppercase">{event.severity}</span>
                  <span>[{formatTagLabel(event.tag, t)}]</span>
                  {event.source ? <span>{event.source}</span> : null}
                </div>
                <div className="break-words">{event.message}</div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
};
