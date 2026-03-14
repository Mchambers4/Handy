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

describe("Footer debug indicators", () => {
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

  it("hides debug indicators in production mode", () => {
    mockUseSettings.mockReturnValue({ settings: { debug_mode: false } });

    render(<Footer />);

    expect(
      screen.queryByLabelText("footer-debug-model-indicators"),
    ).not.toBeInTheDocument();
  });

  it("shows STT/LLM/TTS indicator labels in debug mode", () => {
    mockUseSettings.mockReturnValue({ settings: { debug_mode: true } });

    render(<Footer />);

    expect(screen.getByText("footer.stt")).toBeInTheDocument();
    expect(screen.getByText("footer.llm")).toBeInTheDocument();
    expect(screen.getByText("footer.tts")).toBeInTheDocument();
  });
});
