import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi, beforeEach } from "vitest";
import BootGate from "@/components/onboarding/BootGate";

const mockUseModelBootProvisioning = vi.fn();
const mockUseSettings = vi.fn();

vi.mock("@/hooks/useModelBootProvisioning", () => ({
  useModelBootProvisioning: () => mockUseModelBootProvisioning(),
}));

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => mockUseSettings(),
}));

vi.mock("@/components/settings/UserIdentitySettings", () => ({
  UserIdentitySettings: () => <div data-testid="user-identity-settings" />,
}));

describe("BootGate selective repair", () => {
  beforeEach(() => {
    mockUseModelBootProvisioning.mockReset();
    mockUseSettings.mockReset();
    mockUseSettings.mockReturnValue({
      settings: {
        username: "Jane Doe",
        rank: "Sergeant",
        agency: "Metro PD",
        jurisdiction: "Downtown",
      },
    });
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

    render(<BootGate onComplete={vi.fn()} apiKey="test-key" />);

    expect(screen.getByText("bootProvisioning.categories.tts 2/3")).toBeInTheDocument();
    expect(screen.getByText(/2\/3/)).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.retry")).toBeInTheDocument();
  });
});
