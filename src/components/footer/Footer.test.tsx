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

describe("Footer debug-only selectors", () => {
  beforeEach(() => {
    mockUseSettings.mockReset();
  });

  it("hides model selectors in production mode", () => {
    mockUseSettings.mockReturnValue({ settings: { debug_mode: false } });

    render(<Footer />);

    expect(screen.queryByTestId("model-selector")).not.toBeInTheDocument();
    expect(screen.queryByTestId("llm-selector")).not.toBeInTheDocument();
    expect(screen.queryByTestId("tts-selector")).not.toBeInTheDocument();
  });

  it("shows model selectors in debug mode", () => {
    mockUseSettings.mockReturnValue({ settings: { debug_mode: true } });

    render(<Footer />);

    expect(screen.getByTestId("model-selector")).toBeInTheDocument();
    expect(screen.getByTestId("llm-selector")).toBeInTheDocument();
    expect(screen.getByTestId("tts-selector")).toBeInTheDocument();
  });
});
