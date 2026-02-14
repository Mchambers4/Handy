import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi, beforeEach } from "vitest";
import BootGate from "@/components/onboarding/BootGate";

const mockUseModelBootProvisioning = vi.fn();

vi.mock("@/hooks/useModelBootProvisioning", () => ({
  useModelBootProvisioning: () => mockUseModelBootProvisioning(),
}));

describe("BootGate selective repair", () => {
  beforeEach(() => {
    mockUseModelBootProvisioning.mockReset();
  });

  it("renders selective repair state with ready and failed categories", () => {
    mockUseModelBootProvisioning.mockReturnValue({
      loading: false,
      error: null,
      bootStatus: {
        requiresProvisioning: true,
        bootPhase: "provisioning",
        categories: [
          {
            category: "stt",
            status: "ready",
            progressPercent: 100,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
          {
            category: "llm",
            status: "failed",
            progressPercent: null,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: "LLM model missing",
          },
          {
            category: "tts",
            status: "queued",
            progressPercent: 0,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
        ],
        activeSessionId: "repair-session",
      },
      provisioningState: null,
      isReady: false,
      retry: vi.fn(),
    });

    render(<BootGate onComplete={vi.fn()} />);

    expect(screen.getByText("bootProvisioning.status.ready")).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.status.failed")).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.retry")).toBeInTheDocument();
  });
});
