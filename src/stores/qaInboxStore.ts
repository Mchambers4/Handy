import { create } from "zustand";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { commands } from "@/bindings";
import type { QaThreadSummary } from "@/lib/types";

interface QaInboxStore {
  threads: QaThreadSummary[];
  isLoading: boolean;
  error: string | null;

  initialize: () => Promise<void>;
  loadThreads: () => Promise<void>;
  setThreads: (threads: QaThreadSummary[]) => void;
}

let qaInboxUnlisten: UnlistenFn | null = null;

export const useQaInboxStore = create<QaInboxStore>((set, get) => ({
  threads: [],
  isLoading: false,
  error: null,

  setThreads: (threads) => set({ threads }),

  initialize: async () => {
    set({ isLoading: true });
    await get().loadThreads();

    if (!qaInboxUnlisten) {
      qaInboxUnlisten = await listen("qa-thread-updated", () => {
        void get().loadThreads();
      });
    }

    set({ isLoading: false });
  },

  loadThreads: async () => {
    const result = await commands.listQaThreads();
    if (result.status === "ok") {
      set({ threads: result.data, error: null });
    } else {
      console.error("Failed to load QA threads:", result.error);
      set({ error: result.error ?? "Failed to load QA threads" });
    }
  },
}));
