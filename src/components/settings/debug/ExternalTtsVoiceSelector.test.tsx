import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ExternalTtsVoiceSelector } from "./ExternalTtsVoiceSelector";

const mockGetTtsProviderSettings = vi.fn();
const mockUpdateTtsProviderSettings = vi.fn();

vi.mock("../../../hooks/useSettings", () => ({
  useSettings: () => ({
    getTtsProviderSettings: mockGetTtsProviderSettings,
    updateTtsProviderSettings: mockUpdateTtsProviderSettings,
  }),
}));

describe("ExternalTtsVoiceSelector", () => {
  beforeEach(() => {
    mockGetTtsProviderSettings.mockReset();
    mockUpdateTtsProviderSettings.mockReset();

    mockGetTtsProviderSettings.mockResolvedValue({
      mode: "external",
      external: {
        endpoint: "https://example.test/api/v1/speech/synthesize",
        voiceName: "en-US-Ava:DragonHDLatestNeural",
        tokenApiKeyMasked: "••••1234",
      },
    });
    mockUpdateTtsProviderSettings.mockResolvedValue({
      mode: "external",
      external: {
        endpoint: "https://example.test/api/v1/speech/synthesize",
        voiceName: "en-US-Andrew:DragonHDLatestNeural",
        tokenApiKeyMasked: "••••1234",
      },
    });
  });

  it("hydrates selected voice from settings", async () => {
    render(<ExternalTtsVoiceSelector grouped={true} />);

    const select = await screen.findByTestId("tts-external-voice-select");
    const trigger = within(select).getByRole("button");

    await waitFor(() => {
      expect(trigger).toHaveTextContent(/ava/i);
    });
  });

  it("updates voice selection", async () => {
    render(<ExternalTtsVoiceSelector grouped={true} />);

    const select = await screen.findByTestId("tts-external-voice-select");
    const trigger = within(select).getByRole("button");
    fireEvent.click(trigger);
    fireEvent.click(screen.getByRole("button", { name: /andrew/i }));

    await waitFor(() => {
      expect(mockUpdateTtsProviderSettings).toHaveBeenCalledWith({
        voiceName: "en-US-Andrew:DragonHDLatestNeural",
      });
    });
  });
});
