import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi, beforeEach } from "vitest";
import BootGate from "@/components/onboarding/BootGate";

const mockUseSettings = vi.fn();

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => mockUseSettings(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

vi.mock("sonner", () => ({
  toast: {
    error: vi.fn(),
  },
}));

vi.mock("@/bindings", () => ({
  commands: {
    updateTtsProviderSettings: vi.fn().mockResolvedValue({ status: "ok" }),
    updatePostProcessPrompt: vi.fn().mockResolvedValue({ status: "ok" }),
  },
}));

vi.mock("@/stores/settingsStore", () => ({
  useSettingsStore: {
    getState: () => ({
      updateBinding: vi.fn().mockResolvedValue(undefined),
      updateSetting: vi.fn().mockResolvedValue(undefined),
      setPostProcessProvider: vi.fn().mockResolvedValue(undefined),
      updatePostProcessBaseUrl: vi.fn().mockResolvedValue(undefined),
      updatePostProcessModel: vi.fn().mockResolvedValue(undefined),
      refreshSettings: vi.fn().mockResolvedValue(undefined),
    }),
  },
}));

vi.mock("@/components/onboarding/OnboardingFlow", () => ({
  default: ({ enabled }: { enabled: boolean }) => (
    <div
      data-testid="onboarding-flow"
      data-enabled={enabled ? "true" : "false"}
    />
  ),
}));

vi.mock("@/components/settings/UserIdentitySettings", () => ({
  UserIdentitySettings: () => <div data-testid="user-identity-settings" />,
}));

describe("BootGate", () => {
  beforeEach(() => {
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

  it("renders onboarding shell and identity prompt", () => {
    render(<BootGate onComplete={vi.fn()} apiKey="test-key" />);

    expect(screen.getByText("bootProvisioning.title")).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.subtitle")).toBeInTheDocument();
    expect(
      screen.getByText("bootProvisioning.preparingTools"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("bootProvisioning.confirmIdentityTitle"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("bootProvisioning.confirmIdentityDescription"),
    ).toBeInTheDocument();
  });

  it("calls onComplete when continue is pressed with valid identity", async () => {
    const onComplete = vi.fn();

    render(<BootGate onComplete={onComplete} apiKey="test-key" />);

    const continueButton = screen.getByRole("button", {
      name: "bootProvisioning.continue",
    });

    expect(continueButton).toBeEnabled();
    fireEvent.click(continueButton);

    await waitFor(() => {
      expect(onComplete).toHaveBeenCalledTimes(1);
    });
  });

  it("shows optional download action when provisioning can be skipped", () => {
    const onComplete = vi.fn();

    render(
      <BootGate
        onComplete={onComplete}
        apiKey="test-key"
        requiresProvisioning
        allowProvisioningSkip
      />,
    );

    expect(
      screen.getByRole("button", { name: "bootProvisioning.download" }),
    ).toBeInTheDocument();
  });

  it("keeps continue disabled when required identity fields are missing", () => {
    mockUseSettings.mockReturnValue({
      settings: {
        username: "",
        rank: "Sergeant",
        agency: "Metro PD",
        jurisdiction: "Downtown",
      },
    });

    render(<BootGate onComplete={vi.fn()} apiKey="test-key" />);

    expect(
      screen.getByRole("button", { name: "bootProvisioning.continue" }),
    ).toBeDisabled();
  });

  it("requests bundle install before completing when provisioning is required", () => {
    const onComplete = vi.fn();

    render(
      <BootGate
        onComplete={onComplete}
        apiKey="test-key"
        requiresProvisioning
        allowProvisioningSkip={false}
      />,
    );

    fireEvent.click(
      screen.getByRole("button", { name: "bootProvisioning.continue" }),
    );

    expect(onComplete).not.toHaveBeenCalled();
    expect(screen.getByTestId("onboarding-flow")).toHaveAttribute(
      "data-enabled",
      "true",
    );
  });
});
