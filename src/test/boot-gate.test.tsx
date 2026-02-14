import { render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi, beforeEach } from "vitest";
import BootGate from "@/components/onboarding/BootGate";

const mockUseModelBootProvisioning = vi.fn();

vi.mock("@/hooks/useModelBootProvisioning", () => ({
  useModelBootProvisioning: () => mockUseModelBootProvisioning(),
}));

describe("BootGate", () => {
  beforeEach(() => {
    mockUseModelBootProvisioning.mockReset();
  });

  it("renders checking state while loading", () => {
    mockUseModelBootProvisioning.mockReturnValue({
      loading: true,
      error: null,
      bootStatus: null,
      provisioningState: null,
      isReady: false,
      retry: vi.fn(),
    });

    render(<BootGate onComplete={vi.fn()} />);

    expect(screen.getByText("bootProvisioning.title")).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.subtitle")).toBeInTheDocument();
  });

  it("renders provisioning categories", () => {
    mockUseModelBootProvisioning.mockReturnValue({
      loading: false,
      error: null,
      bootStatus: {
        requiresProvisioning: true,
        bootPhase: "provisioning",
        categories: [
          {
            category: "stt",
            status: "downloading",
            progressPercent: 30,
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
            status: "ready",
            progressPercent: null,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
        ],
        activeSessionId: "session-1",
      },
      provisioningState: null,
      isReady: false,
      retry: vi.fn(),
    });

    render(<BootGate onComplete={vi.fn()} />);

    expect(screen.getByText("bootProvisioning.categories.stt")).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.categories.llm")).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.categories.tts")).toBeInTheDocument();
  });

  it("calls onComplete when state is ready", async () => {
    const onComplete = vi.fn();

    mockUseModelBootProvisioning.mockReturnValue({
      loading: false,
      error: null,
      bootStatus: {
        requiresProvisioning: false,
        bootPhase: "ready",
        categories: [
          {
            category: "stt",
            status: "ready",
            progressPercent: null,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
          {
            category: "llm",
            status: "ready",
            progressPercent: null,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
          {
            category: "tts",
            status: "ready",
            progressPercent: null,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
        ],
        activeSessionId: null,
      },
      provisioningState: {
        sessionId: "session-2",
        bootPhase: "ready",
        categories: [],
        canRetry: false,
      },
      isReady: true,
      retry: vi.fn(),
    });

    render(<BootGate onComplete={onComplete} />);

    await waitFor(() => {
      expect(onComplete).toHaveBeenCalledTimes(1);
    });
  });
});
