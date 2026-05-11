import { beforeEach, describe, expect, it, vi } from "vitest";

type ListenerEvent<T> = { payload: T };

const listenerMap: Record<string, (event: ListenerEvent<any>) => void> = {};

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(
    async (
      eventName: string,
      callback: (event: ListenerEvent<any>) => void,
    ) => {
      listenerMap[eventName] = callback;
      return () => {};
    },
  ),
}));

describe("ttsStore", () => {
  beforeEach(async () => {
    const { useTtsStore } = await import("@/stores/ttsStore");
    useTtsStore.setState({
      availableModels: [],
      selectedModel: null,
      isSpeaking: false,
      isDownloading: false,
      downloadProgress: {},
      error: null,
    });
  });

  it("updates download state and model selection from backend events", async () => {
    const { useTtsStore } = await import("@/stores/ttsStore");

    listenerMap["tts-download-progress"]({
      payload: {
        model_id: "piper-en-us-amy-low",
        downloaded: 100,
        total: 100,
        percentage: 100,
      },
    });

    listenerMap["tts-model-state-changed"]({
      payload: { modelId: "piper-en-us-amy-low", state: "download_started" },
    });

    expect(useTtsStore.getState().isDownloading).toBe(true);
    expect(useTtsStore.getState().selectedModel).toBe("piper-en-us-amy-low");

    listenerMap["tts-model-state-changed"]({
      payload: { modelId: "piper-en-us-amy-low", state: "download_completed" },
    });

    expect(useTtsStore.getState().isDownloading).toBe(false);
    expect(
      useTtsStore.getState().downloadProgress["piper-en-us-amy-low"],
    ).toBeUndefined();
  });

  it("records progress and errors from backend events", async () => {
    const { useTtsStore } = await import("@/stores/ttsStore");

    listenerMap["tts-download-progress"]({
      payload: {
        model_id: "piper-en-us-amy-low",
        downloaded: 50,
        total: 100,
        percentage: 50,
      },
    });

    expect(
      useTtsStore.getState().downloadProgress["piper-en-us-amy-low"]
        ?.percentage,
    ).toBe(50);
    expect(useTtsStore.getState().isDownloading).toBe(true);

    listenerMap["tts-error"]({ payload: { message: "download failed" } });

    expect(useTtsStore.getState().isDownloading).toBe(false);
    expect(useTtsStore.getState().error).toBe("download failed");
  });
});
