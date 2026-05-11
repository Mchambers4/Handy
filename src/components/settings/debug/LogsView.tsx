import { useEffect, useMemo, useRef, useState } from "react";
import { Check, Copy, ChevronsDown } from "lucide-react";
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

const formatSessionLabel = (sessionId: string, t: (key: string) => string) => {
  if (sessionId === "no-session") {
    return t("settings.logs.groups.noSession");
  }

  return `${t("settings.logs.groups.session")} ${sessionId}`;
};

const outcomeDotClass = (outcome: string) => {
  if (outcome === "success") {
    return "bg-green-500";
  }
  if (outcome === "error" || outcome === "timeout") {
    return "bg-red-500";
  }
  if (outcome === "cancelled") {
    return "bg-yellow-500";
  }
  if (outcome === "started") {
    return "bg-blue-500";
  }
  return "bg-mid-gray";
};

export const LogsView: React.FC = () => {
  const { t, i18n } = useTranslation();
  const {
    events,
    filteredEvents,
    availableSeverities,
    availableTags,
    availableStages,
    availableOutcomes,
    selectedSeverities,
    selectedStages,
    selectedOutcomes,
    selectedTags,
    setSelectedSeverities,
    setSelectedStages,
    setSelectedOutcomes,
    setSelectedTags,
    resetFilters,
    groupedEvents,
    collapsedSessionIds,
    toggleSessionCollapsed,
    exportTelemetrySession,
    runTelemetryQuery,
    clearTelemetryEvents,
    isLoading,
    droppedCount,
  } = useDebugLogs();
  const feedRef = useRef<HTMLDivElement>(null);
  const [copiedAll, setCopiedAll] = useState(false);
  const [copiedEntryId, setCopiedEntryId] = useState<string | null>(null);
  const [searchTerm, setSearchTerm] = useState("");
  const [advancedOpen, setAdvancedOpen] = useState(false);
  const [severityFilter, setSeverityFilter] = useState<
    "all" | "debug" | "info" | "warn" | "error"
  >("info");
  const [timeRangeFilter, setTimeRangeFilter] = useState<
    "15m" | "1h" | "6h" | "24h" | "all"
  >("1h");
  const [subsystemFilter, setSubsystemFilter] = useState("all");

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

  const toggleStage = (stage: string) => {
    if (selectedStages.includes(stage as any)) {
      setSelectedStages(selectedStages.filter((value) => value !== stage));
      return;
    }

    setSelectedStages([...selectedStages, stage as any]);
  };

  const toggleOutcome = (outcome: string) => {
    if (selectedOutcomes.includes(outcome as any)) {
      setSelectedOutcomes(
        selectedOutcomes.filter((value) => value !== outcome),
      );
      return;
    }

    setSelectedOutcomes([...selectedOutcomes, outcome as any]);
  };

  const onExportSession = async (sessionId: string) => {
    if (sessionId === "no-session") {
      return;
    }

    try {
      const result = await exportTelemetrySession(sessionId);
      if (result.status !== "ok") {
        return;
      }

      await navigator.clipboard.writeText(result.data.pretty_json);
    } catch (error) {
      console.error("Failed to export telemetry session", error);
    }
  };

  const hasActiveAdvancedFilters =
    selectedSeverities.length > 0 ||
    selectedStages.length > 0 ||
    selectedOutcomes.length > 0 ||
    selectedTags.length > 0;

  const timeRangeMs = useMemo(() => {
    if (timeRangeFilter === "15m") {
      return 15 * 60 * 1000;
    }
    if (timeRangeFilter === "1h") {
      return 60 * 60 * 1000;
    }
    if (timeRangeFilter === "6h") {
      return 6 * 60 * 60 * 1000;
    }
    if (timeRangeFilter === "24h") {
      return 24 * 60 * 60 * 1000;
    }
    return null;
  }, [timeRangeFilter]);

  const now = Date.now();
  const visibleGroupedEvents = useMemo(
    () =>
      Object.fromEntries(
        Object.entries(groupedEvents)
          .map(([sessionId, sessionEvents]) => {
            const visibleSessionEvents = sessionEvents.filter((event) => {
              if (severityFilter !== "all" && event.level !== severityFilter) {
                return false;
              }

              if (
                subsystemFilter !== "all" &&
                event.stage !== subsystemFilter
              ) {
                return false;
              }

              if (timeRangeMs !== null && now - event.ts > timeRangeMs) {
                return false;
              }

              if (searchTerm.trim().length === 0) {
                return true;
              }

              const search = searchTerm.toLowerCase();
              return [
                event.message,
                event.tag,
                event.stage,
                event.level,
                event.outcome,
                event.source ?? "",
              ]
                .join(" ")
                .toLowerCase()
                .includes(search);
            });

            return [sessionId, visibleSessionEvents] as const;
          })
          .filter(([, sessionEvents]) => sessionEvents.length > 0),
      ),
    [
      groupedEvents,
      now,
      searchTerm,
      severityFilter,
      subsystemFilter,
      timeRangeMs,
    ],
  );

  const visibleEvents = useMemo(
    () =>
      Object.values(visibleGroupedEvents).flatMap(
        (sessionEvents) => sessionEvents,
      ),
    [visibleGroupedEvents],
  );

  const hasNoMatches =
    !isLoading && events.length > 0 && visibleEvents.length === 0;

  const copyTextForEvent = (event: (typeof filteredEvents)[number]) =>
    JSON.stringify(event, null, 2);

  const copyVisibleLogs = async () => {
    const visibleOpenEvents = Object.entries(visibleGroupedEvents)
      .filter(([sessionId]) => !collapsedSessionIds.includes(sessionId))
      .flatMap(([, sessionEvents]) => sessionEvents);

    if (visibleOpenEvents.length === 0) {
      return;
    }

    try {
      await navigator.clipboard.writeText(
        JSON.stringify(visibleOpenEvents, null, 2),
      );
      setCopiedAll(true);
      window.setTimeout(() => setCopiedAll(false), 1500);
    } catch (error) {
      console.error("Failed to copy visible telemetry logs", error);
    }
  };

  const copyEvent = async (event: (typeof filteredEvents)[number]) => {
    try {
      await navigator.clipboard.writeText(copyTextForEvent(event));
      setCopiedEntryId(event.id);
      window.setTimeout(
        () =>
          setCopiedEntryId((current) =>
            current === event.id ? null : current,
          ),
        1500,
      );
    } catch (error) {
      console.error("Failed to copy telemetry event", error);
    }
  };

  const scrollToBottom = () => {
    if (!feedRef.current) {
      return;
    }

    feedRef.current.scrollTop = feedRef.current.scrollHeight;
  };

  return (
    <div className="max-w-5xl w-full mx-auto space-y-3">
      <div className="flex items-center justify-between">
        <h2 className="text-lg font-semibold text-text">
          {t("settings.logs.title")}
        </h2>
      </div>

      <div className="rounded-md border border-mid-gray/20 bg-background p-3 space-y-3">
        <div className="flex items-center gap-3 overflow-x-auto whitespace-nowrap">
          <label className="flex items-center gap-2 text-xs text-text/70">
            <span>{t("settings.logs.filters.severity")}</span>
            <select
              value={severityFilter}
              onChange={(event) =>
                setSeverityFilter(event.target.value as typeof severityFilter)
              }
              className="rounded-md border border-mid-gray/20 bg-background px-2 py-1 text-xs text-text"
            >
              <option value="all">
                {t("settings.logs.filters.options.all")}
              </option>
              <option value="debug">DEBUG</option>
              <option value="info">INFO</option>
              <option value="warn">WARN</option>
              <option value="error">ERROR</option>
            </select>
          </label>

          <label className="flex items-center gap-2 text-xs text-text/70">
            <span>{t("settings.logs.filters.timeRange")}</span>
            <select
              value={timeRangeFilter}
              onChange={(event) =>
                setTimeRangeFilter(event.target.value as typeof timeRangeFilter)
              }
              className="rounded-md border border-mid-gray/20 bg-background px-2 py-1 text-xs text-text"
            >
              <option value="15m">
                {t("settings.logs.filters.options.last15m")}
              </option>
              <option value="1h">
                {t("settings.logs.filters.options.last1h")}
              </option>
              <option value="6h">
                {t("settings.logs.filters.options.last6h")}
              </option>
              <option value="24h">
                {t("settings.logs.filters.options.last24h")}
              </option>
              <option value="all">
                {t("settings.logs.filters.options.allTime")}
              </option>
            </select>
          </label>

          <label className="flex items-center gap-2 text-xs text-text/70">
            <span>{t("settings.logs.filters.subsystem")}</span>
            <select
              value={subsystemFilter}
              onChange={(event) => setSubsystemFilter(event.target.value)}
              className="rounded-md border border-mid-gray/20 bg-background px-2 py-1 text-xs text-text"
            >
              <option value="all">
                {t("settings.logs.filters.options.all")}
              </option>
              {availableStages.map((stage) => (
                <option key={stage} value={stage}>
                  {stage}
                </option>
              ))}
            </select>
          </label>
        </div>

        <label className="flex items-center gap-2 text-xs text-text/70">
          <span>{t("settings.logs.filters.search")}</span>
          <input
            value={searchTerm}
            onChange={(event) => setSearchTerm(event.target.value)}
            placeholder={t("settings.logs.filters.searchPlaceholder")}
            className="w-full rounded-md border border-mid-gray/20 bg-background px-2 py-1 text-xs text-text"
          />
        </label>

        <button
          type="button"
          onClick={() => setAdvancedOpen((current) => !current)}
          className="text-xs font-medium text-text/80 hover:text-text"
        >
          {t("settings.logs.filters.advanced")} {advancedOpen ? "▾" : "▸"}
        </button>

        {advancedOpen ? (
          <div className="space-y-3 rounded-md border border-mid-gray/10 p-2">
            <div className="flex flex-wrap items-center gap-2">
              <span className="text-xs text-text/70">
                {t("settings.logs.filters.legacySeverity")}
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
              <span className="text-xs text-text/70">
                {t("settings.logs.filters.stage")}
              </span>
              {availableStages.map((stage) => {
                const active = selectedStages.includes(stage);
                return (
                  <button
                    key={stage}
                    type="button"
                    onClick={() => toggleStage(stage)}
                    className={`rounded-md border px-2 py-1 text-xs ${
                      active
                        ? "border-logo-primary/60 bg-logo-primary/10 text-text"
                        : "border-mid-gray/20 text-text/70"
                    }`}
                  >
                    {stage}
                  </button>
                );
              })}
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <span className="text-xs text-text/70">
                {t("settings.logs.filters.outcome")}
              </span>
              {availableOutcomes.map((outcome) => {
                const active = selectedOutcomes.includes(outcome);
                return (
                  <button
                    key={outcome}
                    type="button"
                    onClick={() => toggleOutcome(outcome)}
                    className={`rounded-md border px-2 py-1 text-xs ${
                      active
                        ? "border-logo-primary/60 bg-logo-primary/10 text-text"
                        : "border-mid-gray/20 text-text/70"
                    }`}
                  >
                    {outcome}
                  </button>
                );
              })}
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <span className="text-xs text-text/70">
                {t("settings.logs.filters.tag")}
              </span>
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

            <div className="flex items-center justify-end gap-2">
              <button
                type="button"
                onClick={() => void runTelemetryQuery()}
                className="rounded-md border border-mid-gray/20 px-2 py-1 text-xs text-text"
              >
                {t("settings.logs.actions.refresh")}
              </button>
              <button
                type="button"
                disabled={events.length === 0}
                onClick={() => void clearTelemetryEvents()}
                className="rounded-md border border-mid-gray/20 px-2 py-1 text-xs text-text disabled:opacity-50"
              >
                {t("settings.logs.actions.clear")}
              </button>
              <button
                type="button"
                disabled={!hasActiveAdvancedFilters}
                onClick={resetFilters}
                className="rounded-md border border-mid-gray/20 px-2 py-1 text-xs text-text disabled:opacity-50"
              >
                {t("settings.logs.filters.reset")}
              </button>
            </div>
          </div>
        ) : null}

        <div className="flex items-center justify-between">
          <span className="text-xs font-medium text-text/80">
            {t("settings.logs.streamLabel")}
          </span>
          <div className="flex items-center gap-2 text-xs text-text/60">
            {t("settings.logs.filters.results", {
              shown: visibleEvents.length,
              total: events.length,
            })}
          </div>
          <div className="inline-flex overflow-hidden rounded-md border border-mid-gray/20">
            <button
              type="button"
              onClick={() => void copyVisibleLogs()}
              disabled={visibleEvents.length === 0}
              title={t("settings.logs.actions.copyVisible")}
              aria-label={t("settings.logs.actions.copyVisible")}
              className="p-1 text-text disabled:opacity-40"
            >
              {copiedAll ? (
                <Check className="h-3.5 w-3.5 text-green-500" />
              ) : (
                <Copy className="h-3.5 w-3.5" />
              )}
            </button>
            <button
              type="button"
              onClick={scrollToBottom}
              title={t("settings.logs.actions.scrollBottom")}
              aria-label={t("settings.logs.actions.scrollBottom")}
              className="border-l border-mid-gray/20 p-1 text-text"
            >
              <ChevronsDown className="h-3.5 w-3.5" />
            </button>
          </div>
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
              onClick={() => {
                setSearchTerm("");
                setSeverityFilter("all");
                setTimeRangeFilter("all");
                setSubsystemFilter("all");
                resetFilters();
              }}
              className="rounded-md border border-mid-gray/20 px-3 py-1 text-xs text-text"
            >
              {t("settings.logs.filters.reset")}
            </button>
          </div>
        ) : (
          <div className="divide-y divide-mid-gray/10">
            {Object.entries(visibleGroupedEvents).map(
              ([sessionId, sessionEvents]) => {
                const collapsed = collapsedSessionIds.includes(sessionId);

                return (
                  <div key={sessionId} className="px-3 py-2">
                    <div className="mb-2 flex items-center justify-between">
                      <button
                        type="button"
                        onClick={() => toggleSessionCollapsed(sessionId)}
                        className="text-xs font-semibold text-text hover:underline"
                      >
                        {collapsed
                          ? t("settings.logs.groups.expand")
                          : t("settings.logs.groups.collapse")}{" "}
                        {formatSessionLabel(sessionId, t)}
                      </button>
                      <button
                        type="button"
                        disabled={sessionId === "no-session"}
                        onClick={() => onExportSession(sessionId)}
                        className="rounded-md border border-mid-gray/20 px-2 py-1 text-xs text-text disabled:opacity-40"
                      >
                        {t("settings.logs.actions.exportSession")}
                      </button>
                    </div>

                    {!collapsed ? (
                      <div className="space-y-2">
                        {sessionEvents.map((event) => (
                          <div
                            key={event.id}
                            className="rounded border border-mid-gray/10 px-2 py-2 font-mono text-xs text-text"
                          >
                            <div className="mb-1 flex items-center justify-between gap-2 text-text/70">
                              <div className="flex min-w-0 items-center gap-2">
                                <span
                                  aria-hidden="true"
                                  className={`h-2 w-2 rounded-full ${outcomeDotClass(event.outcome)}`}
                                />
                                <span>
                                  {formatTimestamp(event.ts, i18n.language)}
                                </span>
                                <span className="uppercase">{event.level}</span>
                                <span>{event.stage}</span>
                                <span>{event.outcome}</span>
                                <span>[{formatTagLabel(event.tag, t)}]</span>
                                {event.source ? (
                                  <span>{event.source}</span>
                                ) : null}
                              </div>
                              <button
                                type="button"
                                onClick={() => void copyEvent(event)}
                                title={t("settings.logs.actions.copyEntry")}
                                aria-label={t(
                                  "settings.logs.actions.copyEntry",
                                )}
                                className="rounded-md border border-mid-gray/20 p-1 text-text"
                              >
                                {copiedEntryId === event.id ? (
                                  <Check className="h-3.5 w-3.5 text-green-500" />
                                ) : (
                                  <Copy className="h-3.5 w-3.5" />
                                )}
                              </button>
                            </div>
                            <div className="break-words">{event.message}</div>
                          </div>
                        ))}
                      </div>
                    ) : null}
                  </div>
                );
              },
            )}
          </div>
        )}
      </div>
    </div>
  );
};
