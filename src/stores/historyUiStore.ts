import { create } from "zustand";

interface HistoryUiStore {
  activeRecordingId: number | null;
  isInterviewMode: boolean;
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
  getLastActivatedAt: (id: number) => number | undefined;
}

export const useHistoryUiStore = create<HistoryUiStore>((set, get) => ({
  activeRecordingId: null,
  isInterviewMode: false,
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

  getLastActivatedAt: (id) => get().lastActivatedAt[id],
}));
