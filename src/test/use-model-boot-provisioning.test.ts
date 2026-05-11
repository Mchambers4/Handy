import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { useModelBootProvisioning } from "@/hooks/useModelBootProvisioning";

const listeners = new Map<string, (event: { payload: unknown }) => void>();

const {
  mockListen,
  mockGetStatus,
  mockGetProvisioningState,
  mockStartProvisioning,
  mockRetryFailedProvisioning,
} = vi.hoisted(() => ({
  mockListen: vi.fn(
    async (event: string, handler: (event: { payload: unknown }) => void) => {
      listeners.set(event, handler);
      return () => {
        listeners.delete(event);
      };
    },
  ),
  mockGetStatus: vi.fn(),
  mockGetProvisioningState: vi.fn(),
  mockStartProvisioning: vi.fn(),
  mockRetryFailedProvisioning: vi.fn(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: mockListen,
}));

vi.mock("@/lib/modelBootClient", () => ({
  modelBootClient: {
    getStatus: mockGetStatus,
    getProvisioningState: mockGetProvisioningState,
    startProvisioning: mockStartProvisioning,
    retryFailedProvisioning: mockRetryFailedProvisioning,
  },
}));

describe("useModelBootProvisioning", () => {
  beforeEach(() => {
    listeners.clear();
    mockListen.mockClear();
    mockGetStatus.mockReset();
    mockGetProvisioningState.mockReset();
    mockStartProvisioning.mockReset();
    mockRetryFailedProvisioning.mockReset();

    mockGetStatus.mockResolvedValue({
      requiresProvisioning: true,
      bootPhase: "checking",
      activeSessionId: null,
      categories: [
        {
          category: "stt",
          status: "queued",
          progressPercent: null,
          downloadedBytes: null,
          totalBytes: null,
          errorMessage: null,
        },
        {
          category: "llm",
          status: "queued",
          progressPercent: null,
          downloadedBytes: null,
          totalBytes: null,
          errorMessage: null,
        },
        {
          category: "tts",
          status: "queued",
          progressPercent: null,
          downloadedBytes: null,
          totalBytes: null,
          errorMessage: null,
        },
      ],
    });

    mockGetProvisioningState.mockResolvedValue({
      sessionId: "session-1",
      bootPhase: "provisioning",
      canRetry: false,
      categories: [
        {
          category: "stt",
          status: "queued",
          progressPercent: null,
          downloadedBytes: null,
          totalBytes: null,
          errorMessage: null,
        },
        {
          category: "llm",
          status: "queued",
          progressPercent: null,
          downloadedBytes: null,
          totalBytes: null,
          errorMessage: null,
        },
        {
          category: "tts",
          status: "queued",
          progressPercent: null,
          downloadedBytes: null,
          totalBytes: null,
          errorMessage: null,
        },
      ],
    });

    mockStartProvisioning.mockResolvedValue({
      accepted: true,
      sessionId: "session-1",
      message: "started",
    });
  });

  it("applies live download progress events to provisioning categories", async () => {
    const { result } = renderHook(() => useModelBootProvisioning(true));

    await waitFor(() => {
      expect(result.current.provisioningState?.sessionId).toBe("session-1");
    });

    act(() => {
      listeners.get("model-download-progress")?.({
        payload: {
          downloaded: 64,
          total: 128,
          percentage: 50,
        },
      });
    });

    const sttCategory = result.current.provisioningState?.categories.find(
      (category) => category.category === "stt",
    );

    expect(sttCategory?.status).toBe("downloading");
    expect(sttCategory?.progressPercent).toBe(50);
    expect(sttCategory?.downloadedBytes).toBe(64);
    expect(sttCategory?.totalBytes).toBe(128);
  });

  it("preserves progress when provisioning state event omits percent", async () => {
    const { result } = renderHook(() => useModelBootProvisioning(true));

    await waitFor(() => {
      expect(result.current.provisioningState?.sessionId).toBe("session-1");
    });

    act(() => {
      listeners.get("model-download-progress")?.({
        payload: {
          downloaded: 128,
          total: 256,
          percentage: 50,
        },
      });
    });

    act(() => {
      listeners.get("model-provisioning-state-changed")?.({
        payload: {
          sessionId: "session-1",
          bootPhase: "provisioning",
          canRetry: false,
          categories: [
            {
              category: "stt",
              status: "downloading",
              progressPercent: null,
              downloadedBytes: null,
              totalBytes: null,
              errorMessage: null,
            },
            {
              category: "llm",
              status: "queued",
              progressPercent: null,
              downloadedBytes: null,
              totalBytes: null,
              errorMessage: null,
            },
            {
              category: "tts",
              status: "queued",
              progressPercent: null,
              downloadedBytes: null,
              totalBytes: null,
              errorMessage: null,
            },
          ],
        },
      });
    });

    const sttCategory = result.current.provisioningState?.categories.find(
      (category) => category.category === "stt",
    );

    expect(sttCategory?.progressPercent).toBe(50);
    expect(sttCategory?.downloadedBytes).toBe(128);
    expect(sttCategory?.totalBytes).toBe(256);
  });
});
