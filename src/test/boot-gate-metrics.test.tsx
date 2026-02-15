import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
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

vi.mock("@/bindings", () => ({
  commands: {
    getAppDirPath: vi.fn().mockResolvedValue({
      status: "ok",
      data: "C:/Users/test/AppData/Roaming/handy",
    }),
  },
}));

function createCategoryState(statuses: [string, string, string], errorMessage?: string) {
  return [
    {
      category: "stt",
      status: statuses[0],
      progressPercent: statuses[0] === "ready" ? 100 : null,
      downloadedBytes: null,
      totalBytes: null,
      errorMessage: null,
    },
    {
      category: "llm",
      status: statuses[1],
      progressPercent: statuses[1] === "ready" ? 100 : null,
      downloadedBytes: null,
      totalBytes: null,
      errorMessage: errorMessage ?? null,
    },
    {
      category: "tts",
      status: statuses[2],
      progressPercent: statuses[2] === "ready" ? 100 : null,
      downloadedBytes: null,
      totalBytes: null,
      errorMessage: null,
    },
  ];
}

describe("BootGate metrics outcome matrix", () => {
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

  it.each([
    {
      name: "all categories ready",
      bootPhase: "ready",
      isReady: true,
      categories: createCategoryState(["ready", "ready", "ready"]),
      showsRetry: false,
      showsDetails: false,
    },
    {
      name: "selective repair after missing category",
      bootPhase: "provisioning",
      isReady: false,
      categories: createCategoryState(["ready", "downloading", "ready"]),
      showsRetry: false,
      showsDetails: false,
    },
    {
      name: "failed provisioning exposes retry and details",
      bootPhase: "error",
      isReady: false,
      categories: createCategoryState(
        ["ready", "failed", "ready"],
        "LLM provisioning failed: network offline",
      ),
      showsRetry: true,
      showsDetails: true,
    },
  ])("renders expected controls for $name", (scenario) => {
    mockUseModelBootProvisioning.mockReturnValue({
      loading: false,
      error: scenario.bootPhase === "error" ? "LLM provisioning failed: network offline" : null,
      bootStatus: {
        requiresProvisioning: !scenario.isReady,
        bootPhase: scenario.bootPhase,
        categories: scenario.categories,
        activeSessionId: "metrics-session",
      },
      provisioningState: null,
      isReady: scenario.isReady,
      retry: vi.fn(),
    });

    render(<BootGate onComplete={vi.fn()} apiKey="test-key" />);

    const retryButton = screen.queryByText("bootProvisioning.retry");
    expect(Boolean(retryButton)).toBe(scenario.showsRetry);

    if (scenario.showsDetails) {
      const detailsButton = screen.getByText("bootProvisioning.viewDetails");
      fireEvent.click(detailsButton);
      expect(screen.getByText("bootProvisioning.detailsLabel")).toBeInTheDocument();
    } else {
      expect(screen.queryByText("bootProvisioning.viewDetails")).not.toBeInTheDocument();
    }
  });
});
