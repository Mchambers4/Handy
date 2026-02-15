import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import BootGate from "@/components/onboarding/BootGate";

const mockRetry = vi.fn();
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

vi.mock("@/bindings", () => ({
  commands: {
    getAppDirPath: vi.fn().mockResolvedValue({
      status: "ok",
      data: "C:/Users/test/AppData/Roaming/handy",
    }),
  },
}));

describe("BootGate failure handling", () => {
  beforeEach(() => {
    mockRetry.mockReset();
    mockRetry.mockResolvedValue(undefined);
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
    mockUseModelBootProvisioning.mockReturnValue({
      loading: false,
      error: "LLM provisioning failed: network offline",
      bootStatus: {
        requiresProvisioning: true,
        bootPhase: "error",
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
            errorMessage: "LLM provisioning failed: network offline",
          },
          {
            category: "tts",
            status: "ready",
            progressPercent: 100,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
        ],
        activeSessionId: "failed-session",
      },
      provisioningState: null,
      isReady: false,
      retry: mockRetry,
    });
  });

  it("shows failure details and diagnostics location", async () => {
    render(<BootGate onComplete={vi.fn()} apiKey="test-key" />);

    fireEvent.click(screen.getByText("bootProvisioning.viewDetails"));

    expect(screen.getByText("bootProvisioning.detailsLabel")).toBeInTheDocument();
    expect(
      screen.getByText("LLM provisioning failed: network offline"),
    ).toBeInTheDocument();

    await waitFor(() => {
      expect(screen.getByText("bootProvisioning.logPathLabel")).toBeInTheDocument();
    });
  });

  it("triggers retry action from CTA", async () => {
    render(<BootGate onComplete={vi.fn()} apiKey="test-key" />);

    fireEvent.click(screen.getByText("bootProvisioning.retry"));

    await waitFor(() => {
      expect(mockRetry).toHaveBeenCalledTimes(1);
    });
  });
});
