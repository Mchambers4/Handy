import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Footer from "@/components/footer/Footer";

const mockUseSettings = vi.fn();
const mockModelBootStatus = vi.fn();

vi.mock("@/bindings", () => ({
  commands: {
    modelBootStatus: (...args: unknown[]) => mockModelBootStatus(...args),
  },
}));

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => mockUseSettings(),
}));

vi.mock("@tauri-apps/api/app", () => ({
  getVersion: vi.fn().mockResolvedValue("0.0.0-test"),
}));

vi.mock("@/components/update-checker/UpdateChecker", () => ({
  default: () => <div data-testid="update-checker" />,
}));

describe("Footer debug indicator visibility regression", () => {
  beforeEach(() => {
    mockUseSettings.mockReset();
    mockModelBootStatus.mockReset();
    mockModelBootStatus.mockResolvedValue({
      status: "ok",
      data: {
        requiresProvisioning: false,
        bootPhase: "ready",
        activeSessionId: null,
        categories: [
          { category: "stt", status: "ready" },
          { category: "llm", status: "ready" },
          { category: "tts", status: "ready" },
        ],
      },
    });
  });

  it("keeps debug indicators hidden when debug mode is disabled", () => {
    mockUseSettings.mockReturnValue({ settings: { debug_mode: false } });
    render(<Footer />);

    expect(
      screen.queryByLabelText("footer-debug-model-indicators"),
    ).not.toBeInTheDocument();
  });

  it("shows debug indicators when debug mode is enabled", () => {
    mockUseSettings.mockReturnValue({ settings: { debug_mode: true } });
    render(<Footer />);

    expect(
      screen.getByLabelText("footer-debug-model-indicators"),
    ).toBeInTheDocument();
  });
});
