import { render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import ModelSelector from "@/components/model-selector/ModelSelector";

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => ({
    settings: { debug_mode: false },
  }),
}));

vi.mock("@/bindings", () => ({
  commands: {
    getAvailableModels: vi.fn().mockResolvedValue({ status: "ok", data: [] }),
    getCurrentModel: vi.fn().mockResolvedValue({ status: "ok", data: "" }),
    getTranscriptionModelStatus: vi
      .fn()
      .mockResolvedValue({ status: "ok", data: "" }),
    setActiveModel: vi.fn().mockResolvedValue({ status: "ok", data: null }),
    downloadModel: vi.fn().mockResolvedValue({ status: "ok", data: null }),
    deleteModel: vi.fn().mockResolvedValue({ status: "ok", data: null }),
    isRecording: vi.fn().mockResolvedValue(false),
  },
}));

vi.mock("@/lib/utils/modelTranslation", () => ({
  getTranslatedModelName: (model: { display_name?: string }) =>
    model.display_name ?? "model",
}));

vi.mock("@/components/model-selector/ModelStatusButton", () => ({
  default: (props: { displayText: string }) => (
    <button data-testid="model-status-button">{props.displayText}</button>
  ),
}));

vi.mock("@/components/model-selector/DownloadProgressDisplay", () => ({
  default: () => <div data-testid="model-progress" />,
}));

vi.mock("@/components/model-selector/ModelDropdown", () => ({
  default: () => <div data-testid="model-dropdown" />,
}));

describe("ModelSelector regression", () => {
  it("renders status and progress controls with debug mode disabled", async () => {
    render(<ModelSelector />);

    await waitFor(() => {
      expect(screen.getByTestId("model-status-button")).toBeInTheDocument();
    });
    expect(screen.getByTestId("model-progress")).toBeInTheDocument();
  });
});
