import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { useModelBundleInstall } from "@/hooks/useModelBundleInstall";

const listeners = new Map<string, (event: { payload: any }) => void>();
const installModelBundleMock = vi.fn();

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(
    async (eventName: string, callback: (event: { payload: any }) => void) => {
      listeners.set(eventName, callback);
      return () => listeners.delete(eventName);
    },
  ),
}));

vi.mock("@/bindings", () => ({
  commands: {
    installModelBundle: (...args: unknown[]) => installModelBundleMock(...args),
  },
}));

describe("useModelBundleInstall telemetry events", () => {
  beforeEach(() => {
    listeners.clear();
    installModelBundleMock.mockReset();
    installModelBundleMock.mockResolvedValue({
      status: "ok",
      data: {
        correlationId: "corr-telemetry",
        version: "2026.02.15",
        appDataDir: "C:/app-data",
        folders: {
          models: "C:/app-data/models",
          ttsModels: "C:/app-data/tts_models",
          llmModels: "C:/app-data/llm_models",
        },
        cleanupDeleted: true,
      },
    });
  });

  it("updates hook state from progress and error event payloads", async () => {
    const { result } = renderHook(() =>
      useModelBundleInstall({ enabled: true, apiKey: "test-key" }),
    );

    await waitFor(() => {
      expect(installModelBundleMock).toHaveBeenCalledTimes(1);
    });

    act(() => {
      listeners.get("download-progress")?.({
        payload: {
          correlationId: "corr-telemetry",
          phase: "download",
          downloadedBytes: 100,
          totalBytes: 200,
          percent: 50,
        },
      });
    });

    expect(result.current.progress?.percent).toBe(50);
    expect(result.current.phase).toBe("downloading");

    act(() => {
      listeners.get("model-bundle-error")?.({
        payload: {
          correlationId: "corr-telemetry",
          phase: "downloading",
          errorCode: "download_network_failure",
          message: "network timeout",
          retryable: true,
        },
      });
    });

    expect(result.current.error?.correlationId).toBe("corr-telemetry");
    expect(result.current.error?.errorCode).toBe("download_network_failure");
    expect(result.current.phase).toBe("error");
  });
});
