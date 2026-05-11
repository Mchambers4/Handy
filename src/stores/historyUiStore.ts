import { create } from "zustand";

interface HistoryUiStore {
  activeRecordingId: number | null;
  isInterviewMode: boolean;
  lastQuickHotkeyActivation: {
    recordingId: number;
    qaThreadId: string;
    at: number;
  } | null;
  lastActivatedAt: Record<number, number>;
  lastArmAt: number | null;
  armNonce: number;
  lastDisarmAt: number | null;
  lastDisarmReason: "ttl" | "blur" | "minimize" | "hide" | "unknown" | null;
  armActiveIncident: (id: number) => void;
  disarmActiveIncident: (
    reason: "ttl" | "blur" | "minimize" | "hide" | "unknown",
  ) => void;
  refreshArmTtl: () => void;
  setInterviewMode: (enabled: boolean) => void;
  seedLastActivatedAt: (
    entries: Array<{ id: number; timestamp: number }>,
  ) => void;
  setLastActivatedAtFromEntries: (
    entries: Array<{ id: number; timestamp: number }>,
  ) => void;
  getLastActivatedAt: (id: number) => number | undefined;
  markQuickHotkeyActivation: (
    recordingId: number,
    qaThreadId: string,
  ) => boolean;
}

export const useHistoryUiStore = create<HistoryUiStore>((set, get) => ({
  activeRecordingId: null,
  isInterviewMode: false,
  lastQuickHotkeyActivation: null,
  lastActivatedAt: {},
  lastArmAt: null,
  armNonce: 0,
  lastDisarmAt: null,
  lastDisarmReason: null,

  armActiveIncident: (id) => {
    const now = Date.now();
    set((state) => ({
      activeRecordingId: id,
      isInterviewMode: false,
      lastActivatedAt: {
        ...state.lastActivatedAt,
        [id]: now,
      },
      lastArmAt: now,
      armNonce: state.armNonce + 1,
    }));
  },

  disarmActiveIncident: (reason) => {
    set((state) => {
      if (state.activeRecordingId === null && !state.isInterviewMode) {
        return {
          lastDisarmAt: Date.now(),
          lastDisarmReason: reason,
        };
      }
      return {
        activeRecordingId: null,
        isInterviewMode: false,
        lastArmAt: null,
        lastDisarmAt: Date.now(),
        lastDisarmReason: reason,
      };
    });
  },

  refreshArmTtl: () => {
    if (get().activeRecordingId === null) {
      return;
    }
    const now = Date.now();
    set((state) => ({
      lastArmAt: now,
      armNonce: state.armNonce + 1,
    }));
  },

  setInterviewMode: (enabled) => {
    set({ isInterviewMode: enabled });
  },

  seedLastActivatedAt: (entries) => {
    if (entries.length === 0) {
      return;
    }

    set((state) => {
      let changed = false;
      const next = { ...state.lastActivatedAt };

      entries.forEach((entry) => {
        if (next[entry.id] === undefined) {
          next[entry.id] = entry.timestamp;
          changed = true;
        }
      });

      if (!changed) {
        return state;
      }

      return { lastActivatedAt: next };
    });
  },

  setLastActivatedAtFromEntries: (entries) => {
    if (entries.length === 0) {
      return;
    }

    set((state) => {
      const next = { ...state.lastActivatedAt };
      entries.forEach((entry) => {
        next[entry.id] = entry.timestamp;
      });
      return { lastActivatedAt: next };
    });
  },

  getLastActivatedAt: (id) => get().lastActivatedAt[id],

  markQuickHotkeyActivation: (recordingId, qaThreadId) => {
    const now = Date.now();
    const last = get().lastQuickHotkeyActivation;
    if (
      last &&
      last.recordingId === recordingId &&
      last.qaThreadId === qaThreadId &&
      now - last.at < 1000
    ) {
      return false;
    }

    set({
      lastQuickHotkeyActivation: {
        recordingId,
        qaThreadId,
        at: now,
      },
    });

    return true;
  },
}));
