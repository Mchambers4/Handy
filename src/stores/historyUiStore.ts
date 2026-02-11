import { create } from "zustand";

interface HistoryUiStore {
  activeRecordingId: number | null;
  lastActivatedAt: Record<number, number>;
  setActiveRecording: (id: number | null) => void;
  getLastActivatedAt: (id: number) => number | undefined;
}

export const useHistoryUiStore = create<HistoryUiStore>((set, get) => ({
  activeRecordingId: null,
  lastActivatedAt: {},

  setActiveRecording: (id) => {
    if (id === null) {
      set({ activeRecordingId: null });
      return;
    }

    const now = Date.now();
    set((state) => ({
      activeRecordingId: id,
      lastActivatedAt: {
        ...state.lastActivatedAt,
        [id]: now,
      },
    }));
  },

  getLastActivatedAt: (id) => get().lastActivatedAt[id],
}));
