import { create } from "zustand";
import { listen } from "@tauri-apps/api/event";

type TtsModelInfo = {
  id: string;
  display_name: string;
  language: string;
  installed: boolean;
  downloading: boolean;
  download_url?: string | null;
};

type TtsDownloadProgress = {
  model_id: string;
  downloaded: number;
  total: number;
  percentage: number;
};

interface TtsStoreState {
  availableModels: TtsModelInfo[];
  selectedModel: string | null;
  isSpeaking: boolean;
  isDownloading: boolean;
  downloadProgress: Record<string, TtsDownloadProgress>;
  error: string | null;
  setAvailableModels: (models: TtsModelInfo[]) => void;
  setSelectedModel: (modelId: string | null) => void;
  setIsSpeaking: (isSpeaking: boolean) => void;
  setIsDownloading: (isDownloading: boolean) => void;
  setError: (error: string | null) => void;
}

export const useTtsStore = create<TtsStoreState>((set) => ({
  availableModels: [],
  selectedModel: null,
  isSpeaking: false,
  isDownloading: false,
  downloadProgress: {},
  error: null,
  setAvailableModels: (models) => set({ availableModels: models }),
  setSelectedModel: (modelId) => set({ selectedModel: modelId }),
  setIsSpeaking: (isSpeaking) => set({ isSpeaking }),
  setIsDownloading: (isDownloading) => set({ isDownloading }),
  setError: (error) => set({ error }),
}));

listen<{ modelId?: string; state: string }>(
  "tts-model-state-changed",
  (event) => {
    const payload = event.payload;
    if (payload.state === "download_started") {
      useTtsStore.getState().setIsDownloading(true);
    }
    if (
      payload.state === "download_completed" ||
      payload.state === "download_failed"
    ) {
      useTtsStore.setState((state) => {
        const nextProgress = { ...state.downloadProgress };
        if (payload.modelId) {
          delete nextProgress[payload.modelId];
        }

        return {
          isDownloading: Object.keys(nextProgress).length > 0,
          downloadProgress: nextProgress,
        };
      });
    }
    if (payload.modelId) {
      useTtsStore.getState().setSelectedModel(payload.modelId);
    }
  },
);

listen<TtsDownloadProgress>("tts-download-progress", (event) => {
  const payload = event.payload;
  useTtsStore.setState((state) => ({
    isDownloading: true,
    downloadProgress: {
      ...state.downloadProgress,
      [payload.model_id]: payload,
    },
  }));
});

listen("tts-speaking-started", () => {
  useTtsStore.getState().setIsSpeaking(true);
});

listen("tts-speaking-finished", () => {
  useTtsStore.getState().setIsSpeaking(false);
});

listen<{ message: string }>("tts-error", (event) => {
  useTtsStore.setState((state) => ({
    ...state,
    isSpeaking: false,
    isDownloading: false,
    downloadProgress: {},
    error: event.payload.message,
  }));
});
