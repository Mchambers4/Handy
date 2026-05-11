import { useEffect, useMemo, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  commands,
  type DiagnosticEvent,
  type DebugLogSeverity,
  type TelemetryOutcome,
  type TelemetryStage,
} from "@/bindings";
import { useDebugLogStore } from "@/stores/debugLogStore";

export const useDebugLogs = () => {
  const events = useDebugLogStore((state) => state.events);
  const availableSeverities = useDebugLogStore(
    (state) => state.availableSeverities,
  );
  const availableTags = useDebugLogStore((state) => state.availableTags);
  const availableStages = useDebugLogStore((state) => state.availableStages);
  const availableOutcomes = useDebugLogStore(
    (state) => state.availableOutcomes,
  );
  const selectedSeverities = useDebugLogStore(
    (state) => state.selectedSeverities,
  );
  const selectedTags = useDebugLogStore((state) => state.selectedTags);
  const selectedStages = useDebugLogStore((state) => state.selectedStages);
  const selectedOutcomes = useDebugLogStore((state) => state.selectedOutcomes);
  const droppedCount = useDebugLogStore((state) => state.droppedCount);
  const setSnapshot = useDebugLogStore((state) => state.setSnapshot);
  const setQueryResult = useDebugLogStore((state) => state.setQueryResult);
  const setAvailableTags = useDebugLogStore((state) => state.setAvailableTags);
  const appendEvent = useDebugLogStore((state) => state.appendEvent);
  const setSelectedSeverities = useDebugLogStore(
    (state) => state.setSelectedSeverities,
  );
  const setSelectedStages = useDebugLogStore(
    (state) => state.setSelectedStages,
  );
  const setSelectedOutcomes = useDebugLogStore(
    (state) => state.setSelectedOutcomes,
  );
  const setSelectedTags = useDebugLogStore((state) => state.setSelectedTags);
  const clearEvents = useDebugLogStore((state) => state.clearEvents);
  const collapsedSessionIds = useDebugLogStore(
    (state) => state.collapsedSessionIds,
  );
  const toggleSessionCollapsed = useDebugLogStore(
    (state) => state.toggleSessionCollapsed,
  );
  const getGroupedEvents = useDebugLogStore((state) => state.getGroupedEvents);
  const resetFilters = useDebugLogStore((state) => state.resetFilters);

  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    let unlisten: UnlistenFn | null = null;

    const initialize = async () => {
      try {
        const taxonomyResult = await commands.getDebugLogTaxonomy();
        if (taxonomyResult.status === "ok") {
          setAvailableTags(taxonomyResult.data.tags);
        }

        const snapshotResult = await commands.getDebugLogsSnapshot(null, null);
        if (snapshotResult.status === "ok") {
          setSnapshot(snapshotResult.data);
        }

        const subscriptionResult = await commands.subscribeDebugLogs();
        if (subscriptionResult.status === "ok") {
          unlisten = await listen<DiagnosticEvent>(
            subscriptionResult.data.event_name,
            (event) => {
              appendEvent(event.payload);
            },
          );
        }
      } catch (error) {
        console.error("Failed to initialize debug logs:", error);
      } finally {
        setIsLoading(false);
      }
    };

    void initialize();

    return () => {
      if (unlisten) {
        unlisten();
      }
    };
  }, [appendEvent, setSnapshot, setAvailableTags]);

  const severityCounts = useMemo(() => {
    const counts: Record<DebugLogSeverity, number> = {
      debug: 0,
      info: 0,
      warn: 0,
      error: 0,
    };

    events.forEach((event) => {
      counts[event.severity] += 1;
    });

    return counts;
  }, [events]);

  const filteredEvents = useMemo(
    () =>
      events.filter((event) => {
        const severityMatch =
          selectedSeverities.length === 0
            ? true
            : selectedSeverities.includes(event.level);

        const stageMatch =
          selectedStages.length === 0
            ? true
            : selectedStages.includes(event.stage);

        const outcomeMatch =
          selectedOutcomes.length === 0
            ? true
            : selectedOutcomes.includes(event.outcome);

        const tagMatch =
          selectedTags.length === 0 ? true : selectedTags.includes(event.tag);

        return severityMatch && stageMatch && outcomeMatch && tagMatch;
      }),
    [
      events,
      selectedSeverities,
      selectedStages,
      selectedOutcomes,
      selectedTags,
    ],
  );

  const groupedEvents = useMemo(
    () => getGroupedEvents(),
    [filteredEvents, getGroupedEvents],
  );

  const runTelemetryQuery = async () => {
    const result = await commands.telemetryGetEvents({
      since_ts: null,
      levels: selectedSeverities.length > 0 ? selectedSeverities : null,
      stages: selectedStages.length > 0 ? selectedStages : null,
      session_id: null,
      limit: null,
    });

    if (result.status === "ok") {
      setQueryResult(result.data);
    }
  };

  const clearTelemetryEvents = async () => {
    const result = await commands.telemetryClearEvents();
    if (result.status === "ok") {
      clearEvents();
    }
  };

  const exportTelemetrySession = async (sessionId: string) =>
    commands.telemetryExportSession(sessionId);

  return {
    events,
    filteredEvents,
    groupedEvents,
    availableSeverities,
    availableStages,
    availableOutcomes,
    availableTags,
    selectedSeverities,
    selectedStages,
    selectedOutcomes,
    selectedTags,
    setSelectedSeverities,
    setSelectedStages,
    setSelectedOutcomes,
    setSelectedTags,
    resetFilters,
    collapsedSessionIds,
    toggleSessionCollapsed,
    droppedCount,
    severityCounts,
    runTelemetryQuery,
    clearTelemetryEvents,
    exportTelemetrySession,
    isLoading,
  };
};
