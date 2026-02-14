import { render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import LlmModelSelector from "@/components/llm-model-selector/LlmModelSelector";

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => ({
    settings: { debug_mode: false },
  }),
}));

vi.mock("@/hooks/useLlmModels", () => ({
  useLlmModels: () => ({
    fetchModels: vi.fn().mockResolvedValue({ status: "ok", data: [] }),
    fetchCurrentModel: vi.fn().mockResolvedValue({ status: "ok", data: "" }),
    setActiveModel: vi.fn().mockResolvedValue({ status: "ok", data: null }),
    downloadModel: vi.fn().mockResolvedValue({ status: "ok", data: null }),
    deleteModel: vi.fn().mockResolvedValue({ status: "ok", data: null }),
  }),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn().mockResolvedValue("none"),
}));

vi.mock("@/components/model-selector/ModelStatusButton", () => ({
  default: (props: { displayText: string }) => (
    <button data-testid="llm-status-button">{props.displayText}</button>
  ),
}));

vi.mock("@/components/model-selector/DownloadProgressDisplay", () => ({
  default: () => <div data-testid="llm-progress" />,
}));

vi.mock("@/components/llm-model-selector/LlmModelDropdown", () => ({
  default: () => <div data-testid="llm-dropdown" />,
}));

describe("LlmModelSelector regression", () => {
  it("renders status and progress controls with debug mode disabled", async () => {
    render(<LlmModelSelector />);

    await waitFor(() => {
      expect(screen.getByTestId("llm-status-button")).toBeInTheDocument();
    });
    expect(screen.getByTestId("llm-progress")).toBeInTheDocument();
  });
});
