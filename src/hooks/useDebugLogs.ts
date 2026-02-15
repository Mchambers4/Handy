import { useEffect, useMemo, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  commands,
  type DiagnosticEvent,
  type DebugLogSeverity,
} from "@/bindings";
import { useDebugLogStore } from "@/stores/debugLogStore";

export const useDebugLogs = () => {
  const events = useDebugLogStore((state) => state.events);
  const availableSeverities = useDebugLogStore(
    (state) => state.availableSeverities,
  );
  const availableTags = useDebugLogStore((state) => state.availableTags);
  const selectedSeverities = useDebugLogStore(
    (state) => state.selectedSeverities,
  );
  const selectedTags = useDebugLogStore((state) => state.selectedTags);
  const droppedCount = useDebugLogStore((state) => state.droppedCount);
  const setSnapshot = useDebugLogStore((state) => state.setSnapshot);
  const setAvailableTags = useDebugLogStore((state) => state.setAvailableTags);
  const appendEvent = useDebugLogStore((state) => state.appendEvent);
  const setSelectedSeverities = useDebugLogStore(
    (state) => state.setSelectedSeverities,
  );
  const setSelectedTags = useDebugLogStore((state) => state.setSelectedTags);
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
  }, [appendEvent, setSnapshot]);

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
            : selectedSeverities.includes(event.severity);

        const tagMatch =
          selectedTags.length === 0 ? true : selectedTags.includes(event.tag);

        return severityMatch && tagMatch;
      }),
    [events, selectedSeverities, selectedTags],
  );

  return {
    events,
    filteredEvents,
    availableSeverities,
    availableTags,
    selectedSeverities,
    selectedTags,
    setSelectedSeverities,
    setSelectedTags,
    resetFilters,
    droppedCount,
    severityCounts,
    isLoading,
  };
};
