import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { TtsProviderModeSelector } from "@/components/settings/debug/TtsProviderModeSelector";

const mockGetTtsProviderSettings = vi.fn();
const mockUpdateTtsProviderSettings = vi.fn();
const mockRefreshSettings = vi.fn();

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => ({
    getSetting: (key: string) => {
      if (key === "tts_provider_mode") {
        return "internal";
      }
      return undefined;
    },
    getTtsProviderSettings: mockGetTtsProviderSettings,
    updateTtsProviderSettings: mockUpdateTtsProviderSettings,
    refreshSettings: mockRefreshSettings,
  }),
}));

describe("TTS provider mode persistence", () => {
  beforeEach(() => {
    mockGetTtsProviderSettings.mockReset();
    mockUpdateTtsProviderSettings.mockReset();
    mockRefreshSettings.mockReset();
  });

  it("hydrates provider mode from persisted provider settings", async () => {
    mockGetTtsProviderSettings.mockResolvedValue({
      mode: "external",
      external: {
        endpoint: "https://example.test/v1/speech/synthesize",
        voiceName: "en-US-Ava:DragonHDLatestNeural",
        tokenApiKeyMasked: "••••1234",
      },
    });

    render(<TtsProviderModeSelector grouped={true} />);

    const select = await screen.findByTestId("tts-provider-mode-select");
    const trigger = within(select).getByRole("button");
    await waitFor(() => {
      expect(trigger).toHaveTextContent(/external/i);
    });
  });

  it("persists provider mode changes through provider settings command", async () => {
    mockGetTtsProviderSettings.mockResolvedValue({
      mode: "internal",
      external: null,
    });
    mockUpdateTtsProviderSettings.mockResolvedValue({
      mode: "external",
      external: null,
    });
    mockRefreshSettings.mockResolvedValue(undefined);

    render(<TtsProviderModeSelector grouped={true} />);

    const select = await screen.findByTestId("tts-provider-mode-select");
    const trigger = within(select).getByRole("button");
    fireEvent.click(trigger);
    fireEvent.click(screen.getByRole("button", { name: /external/i }));

    await waitFor(() => {
      expect(mockUpdateTtsProviderSettings).toHaveBeenCalledWith({
        mode: "external",
      });
    });
    expect(mockRefreshSettings).toHaveBeenCalledTimes(1);
  });
});
