import { create } from "zustand";
import type {
  DebugLogSeverity,
  DebugLogsSnapshot,
  DiagnosticEvent,
  TelemetryOutcome,
  TelemetryQueryResult,
  TelemetryStage,
} from "@/bindings";

interface DebugLogStore {
  events: DiagnosticEvent[];
  selectedSeverities: DebugLogSeverity[];
  selectedStages: TelemetryStage[];
  selectedOutcomes: TelemetryOutcome[];
  selectedTags: string[];
  availableSeverities: DebugLogSeverity[];
  availableStages: TelemetryStage[];
  availableOutcomes: TelemetryOutcome[];
  availableTags: string[];
  bufferCapacity: number;
  droppedCount: number;
  collapsedSessionIds: string[];

  setSnapshot: (snapshot: DebugLogsSnapshot) => void;
  setQueryResult: (result: TelemetryQueryResult) => void;
  setAvailableTags: (tags: string[]) => void;
  appendEvent: (event: DiagnosticEvent) => void;
  setSelectedSeverities: (severities: DebugLogSeverity[]) => void;
  setSelectedStages: (stages: TelemetryStage[]) => void;
  setSelectedOutcomes: (outcomes: TelemetryOutcome[]) => void;
  setSelectedTags: (tags: string[]) => void;
  clearEvents: () => void;
  setSessionCollapsed: (sessionId: string, collapsed: boolean) => void;
  toggleSessionCollapsed: (sessionId: string) => void;
  resetFilters: () => void;
  getFilteredEvents: () => DiagnosticEvent[];
  getGroupedEvents: () => Record<string, DiagnosticEvent[]>;
}

const DEFAULT_SEVERITIES: DebugLogSeverity[] = [
  "debug",
  "info",
  "warn",
  "error",
];

export const useDebugLogStore = create<DebugLogStore>((set, get) => ({
  events: [],
  selectedSeverities: [],
  selectedStages: [],
  selectedOutcomes: [],
  selectedTags: [],
  availableSeverities: DEFAULT_SEVERITIES,
  availableStages: [],
  availableOutcomes: [],
  availableTags: [],
  bufferCapacity: 2000,
  droppedCount: 0,
  collapsedSessionIds: [],

  setSnapshot: (snapshot) => {
    set({
      events: snapshot.events,
      availableSeverities: snapshot.available_severities,
      availableStages: snapshot.available_stages,
      availableOutcomes: snapshot.available_outcomes,
      availableTags: snapshot.available_tags,
      bufferCapacity: snapshot.buffer_capacity,
      droppedCount: snapshot.dropped_count,
    });
  },

  setQueryResult: (result) => {
    set({
      events: result.events,
      droppedCount: result.dropped_count,
    });
  },

  setAvailableTags: (tags) => {
    set({ availableTags: tags });
  },

  appendEvent: (event) => {
    set((state) => {
      const events = [...state.events, event];
      return {
        events,
      };
    });
  },

  setSelectedSeverities: (severities) => {
    set({ selectedSeverities: severities });
  },

  setSelectedStages: (stages) => {
    set({ selectedStages: stages });
  },

  setSelectedOutcomes: (outcomes) => {
    set({ selectedOutcomes: outcomes });
  },

  setSelectedTags: (tags) => {
    set({ selectedTags: tags });
  },

  clearEvents: () => {
    set({ events: [], droppedCount: 0, collapsedSessionIds: [] });
  },

  setSessionCollapsed: (sessionId, collapsed) => {
    set((state) => {
      if (collapsed) {
        if (state.collapsedSessionIds.includes(sessionId)) {
          return state;
        }
        return {
          collapsedSessionIds: [...state.collapsedSessionIds, sessionId],
        };
      }

      return {
        collapsedSessionIds: state.collapsedSessionIds.filter(
          (value) => value !== sessionId,
        ),
      };
    });
  },

  toggleSessionCollapsed: (sessionId) => {
    set((state) => {
      if (state.collapsedSessionIds.includes(sessionId)) {
        return {
          collapsedSessionIds: state.collapsedSessionIds.filter(
            (value) => value !== sessionId,
          ),
        };
      }

      return { collapsedSessionIds: [...state.collapsedSessionIds, sessionId] };
    });
  },

  resetFilters: () => {
    set({
      selectedSeverities: [],
      selectedStages: [],
      selectedOutcomes: [],
      selectedTags: [],
    });
  },

  getFilteredEvents: () => {
    const {
      events,
      selectedSeverities,
      selectedStages,
      selectedOutcomes,
      selectedTags,
    } = get();

    return events.filter((event) => {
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
    });
  },

  getGroupedEvents: () => {
    const grouped: Record<string, DiagnosticEvent[]> = {};
    const events = get().getFilteredEvents();

    for (const event of events) {
      const key = event.session_id ?? "no-session";
      if (!grouped[key]) {
        grouped[key] = [];
      }
      grouped[key].push(event);
    }

    Object.values(grouped).forEach((sessionEvents) => {
      sessionEvents.sort((left, right) => {
        if (left.ts === right.ts) {
          return left.seq - right.seq;
        }
        return left.ts - right.ts;
      });
    });

    return grouped;
  },
}));
