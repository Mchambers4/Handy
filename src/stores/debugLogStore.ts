import { create } from "zustand";
import type {
  DebugLogSeverity,
  DebugLogsSnapshot,
  DiagnosticEvent,
} from "@/bindings";

interface DebugLogStore {
  events: DiagnosticEvent[];
  selectedSeverities: DebugLogSeverity[];
  selectedTags: string[];
  availableSeverities: DebugLogSeverity[];
  availableTags: string[];
  bufferCapacity: number;
  droppedCount: number;

  setSnapshot: (snapshot: DebugLogsSnapshot) => void;
  setAvailableTags: (tags: string[]) => void;
  appendEvent: (event: DiagnosticEvent) => void;
  setSelectedSeverities: (severities: DebugLogSeverity[]) => void;
  setSelectedTags: (tags: string[]) => void;
  resetFilters: () => void;
  getFilteredEvents: () => DiagnosticEvent[];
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
  selectedTags: [],
  availableSeverities: DEFAULT_SEVERITIES,
  availableTags: [],
  bufferCapacity: 5000,
  droppedCount: 0,

  setSnapshot: (snapshot) => {
    set({
      events: snapshot.events,
      availableSeverities: snapshot.available_severities,
      availableTags: snapshot.available_tags,
      bufferCapacity: snapshot.buffer_capacity,
      droppedCount: snapshot.dropped_count,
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

  setSelectedTags: (tags) => {
    set({ selectedTags: tags });
  },

  resetFilters: () => {
    set({ selectedSeverities: [], selectedTags: [] });
  },

  getFilteredEvents: () => {
    const { events, selectedSeverities, selectedTags } = get();

    return events.filter((event) => {
      const severityMatch =
        selectedSeverities.length === 0
          ? true
          : selectedSeverities.includes(event.severity);

      const tagMatch =
        selectedTags.length === 0 ? true : selectedTags.includes(event.tag);

      return severityMatch && tagMatch;
    });
  },
}));
