import { fireEvent, render, screen } from "@testing-library/react";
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

describe("BootGate", () => {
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

  it("renders checking state while loading", () => {
    mockUseModelBootProvisioning.mockReturnValue({
      loading: true,
      error: null,
      bootStatus: null,
      provisioningState: null,
      isReady: false,
      retry: vi.fn(),
    });

    render(<BootGate onComplete={vi.fn()} apiKey="test-key" />);

    expect(screen.getByText("bootProvisioning.title")).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.subtitle")).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.preparingTools")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "bootProvisioning.continue" })).toBeDisabled();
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

    render(<BootGate onComplete={vi.fn()} apiKey="test-key" />);

    expect(screen.getByText("bootProvisioning.categories.stt 1/3")).toBeInTheDocument();
    expect(
      screen.getByText("bootProvisioning.status.downloadingWithPercent"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("✔ bootProvisioning.categories.tts: bootProvisioning.status.ready"),
    ).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.categories.llm 3/3")).toBeInTheDocument();
    expect(screen.getByText(/1\/3/)).toBeInTheDocument();
    expect(screen.getByText("bootProvisioning.confirmIdentityTitle")).toBeInTheDocument();
    expect(
      screen.getByText("bootProvisioning.confirmIdentityDescription"),
    ).toBeInTheDocument();
  });

  it("requires clicking continue when state is ready", () => {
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

    render(<BootGate onComplete={onComplete} apiKey="test-key" />);

    const continueButton = screen.getByRole("button", {
      name: "bootProvisioning.continue",
    });

    expect(continueButton).toBeEnabled();
    fireEvent.click(continueButton);

    expect(onComplete).toHaveBeenCalledTimes(1);
  });

  it("keeps continue disabled while downloading", () => {
    const onComplete = vi.fn();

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
            progressPercent: 78,
            downloadedBytes: 780,
            totalBytes: 1000,
            errorMessage: null,
          },
        ],
        activeSessionId: "session-3",
      },
      provisioningState: null,
      isReady: false,
      retry: vi.fn(),
    });

    render(<BootGate onComplete={onComplete} apiKey="test-key" />);

    const continueButton = screen.getByRole("button", {
      name: "bootProvisioning.continue",
    });

    expect(continueButton).toBeDisabled();
    fireEvent.click(continueButton);
    expect(onComplete).not.toHaveBeenCalled();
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
            progressPercent: 100,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
          {
            category: "tts",
            status: "ready",
            progressPercent: 100,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
          {
            category: "llm",
            status: "ready",
            progressPercent: 100,
            downloadedBytes: null,
            totalBytes: null,
            errorMessage: null,
          },
        ],
        activeSessionId: null,
      },
      provisioningState: {
        sessionId: "session-identity",
        bootPhase: "ready",
        categories: [],
        canRetry: false,
      },
      isReady: true,
      retry: vi.fn(),
    });

    render(<BootGate onComplete={vi.fn()} apiKey="test-key" />);

    expect(
      screen.getByRole("button", { name: "bootProvisioning.continue" }),
    ).toBeDisabled();
  });
});
