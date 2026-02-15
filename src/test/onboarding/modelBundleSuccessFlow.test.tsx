import { render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { InstallModelBundleResponse } from "@/lib/types";
import OnboardingFlow from "@/components/onboarding/OnboardingFlow";

const mockUseModelBundleInstall = vi.fn();

vi.mock("@/hooks/useModelBundleInstall", () => ({
  useModelBundleInstall: () => mockUseModelBundleInstall(),
}));

describe("OnboardingFlow model bundle success", () => {
  beforeEach(() => {
    mockUseModelBundleInstall.mockReset();
  });

  it("renders preparing phase and notifies success when bundle install completes", async () => {
    const onSuccess = vi.fn();
    const response: InstallModelBundleResponse = {
      correlationId: "corr-1",
      version: "2026.02.15",
      appDataDir: "C:/Users/test/AppData/Roaming/handy",
      folders: {
        models: "C:/Users/test/AppData/Roaming/handy/models",
        ttsModels: "C:/Users/test/AppData/Roaming/handy/tts_models",
        llmModels: "C:/Users/test/AppData/Roaming/handy/llm_models",
      },
      cleanupDeleted: true,
    };

    mockUseModelBundleInstall.mockReturnValue({
      phase: "extracting",
      progress: {
        phase: "extract",
        percent: 64,
      },
      error: null,
      response,
      canRetry: false,
      canRedownload: false,
      shouldReturnToKey: false,
      retry: vi.fn().mockResolvedValue(undefined),
      redownload: vi.fn().mockResolvedValue(undefined),
    });

    render(
      <OnboardingFlow
        enabled
        apiKey="test-key"
        onBackToKey={vi.fn()}
        onSuccess={onSuccess}
      />,
    );

    expect(screen.getByText("onboarding.modelBundle.prepareTitle")).toBeInTheDocument();
    expect(screen.getByText("64%")).toBeInTheDocument();

    await waitFor(() => {
      expect(onSuccess).toHaveBeenCalledTimes(1);
      expect(onSuccess).toHaveBeenCalledWith(response);
    });
  });
});
