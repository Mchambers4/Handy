import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Footer from "@/components/footer/Footer";

const mockUseSettings = vi.fn();

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => mockUseSettings(),
}));

vi.mock("@tauri-apps/api/app", () => ({
  getVersion: vi.fn().mockResolvedValue("0.0.0-test"),
}));

vi.mock("@/bindings", () => ({
  commands: {
    modelBootStatus: vi.fn().mockResolvedValue({
      status: "ok",
      data: {
        categories: [
          { category: "stt", status: "ready" },
          { category: "llm", status: "ready" },
          { category: "tts", status: "ready" },
        ],
      },
    }),
  },
}));

vi.mock("@/components/model-selector", () => ({
  default: () => <div data-testid="model-selector" />,
}));

vi.mock("@/components/llm-model-selector", () => ({
  default: () => <div data-testid="llm-selector" />,
}));

vi.mock("@/components/tts-model-selector", () => ({
  default: () => <div data-testid="tts-selector" />,
}));

vi.mock("@/components/update-checker/UpdateChecker", () => ({
  default: () => <div data-testid="update-checker" />,
}));

describe("LlmModelSelector visibility regression", () => {
  beforeEach(() => {
    mockUseSettings.mockReset();
  });

  it("is hidden when debug mode is disabled", () => {
    mockUseSettings.mockReturnValue({ settings: { debug_mode: false } });
    render(<Footer />);

    expect(screen.queryByTestId("llm-selector")).not.toBeInTheDocument();
  });

  it("remains hidden when debug mode is enabled", () => {
    mockUseSettings.mockReturnValue({ settings: { debug_mode: true } });
    render(<Footer />);

    expect(screen.queryByTestId("llm-selector")).not.toBeInTheDocument();
  });
});
