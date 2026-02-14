import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ExternalTtsSettingsForm } from "./ExternalTtsSettingsForm";

const mockGetTtsProviderSettings = vi.fn();
const mockSetTtsProviderApiKey = vi.fn();
const mockUpdateTtsProviderSettings = vi.fn();

vi.mock("../../../hooks/useSettings", () => ({
  useSettings: () => ({
    getTtsProviderSettings: mockGetTtsProviderSettings,
    setTtsProviderApiKey: mockSetTtsProviderApiKey,
    updateTtsProviderSettings: mockUpdateTtsProviderSettings,
  }),
}));

describe("ExternalTtsSettingsForm", () => {
  beforeEach(() => {
    mockGetTtsProviderSettings.mockReset();
    mockSetTtsProviderApiKey.mockReset();
    mockUpdateTtsProviderSettings.mockReset();

    mockGetTtsProviderSettings.mockResolvedValue({
      mode: "external",
      external: {
        endpoint: "https://example.test/v1/speech/synthesize",
        voiceName: "en-US-Ava:DragonHDLatestNeural",
        tokenApiKeyMasked: "••••1234",
      },
    });
    mockUpdateTtsProviderSettings.mockResolvedValue({
      mode: "external",
      external: {
        endpoint: "https://example.test/v1/speech/synthesize",
        voiceName: "en-US-Ava:DragonHDLatestNeural",
        tokenApiKeyMasked: "••••9999",
      },
    });
    mockSetTtsProviderApiKey.mockResolvedValue("••••9999");
  });

  it("allows typing without being reset by reload effects", async () => {
    render(<ExternalTtsSettingsForm grouped={true} />);

    const endpointInput = await screen.findByTestId("tts-endpoint-input");

    fireEvent.change(endpointInput, {
      target: { value: "https://new.example/v1/speech/synthesize" },
    });

    await waitFor(() => {
      expect((endpointInput as HTMLInputElement).value).toBe(
        "https://new.example/v1/speech/synthesize",
      );
    });
  });

  it("sends token API key when saving", async () => {
    render(<ExternalTtsSettingsForm grouped={true} />);

    const apiKeyInput = await screen.findByTestId("tts-token-api-key-input");
    fireEvent.change(apiKeyInput, { target: { value: "test-token-key" } });

    const saveButton = screen.getByTestId("external-tts-save-button");
    fireEvent.click(saveButton);

    await waitFor(() => {
      expect(mockSetTtsProviderApiKey).toHaveBeenCalledWith("test-token-key");
    });
  });

  it("shows save error when provider settings update fails", async () => {
    mockUpdateTtsProviderSettings.mockRejectedValueOnce(
      new Error("secure storage write failed"),
    );

    render(<ExternalTtsSettingsForm grouped={true} />);

    const apiKeyInput = await screen.findByTestId("tts-token-api-key-input");
    fireEvent.change(apiKeyInput, { target: { value: "test-token-key" } });

    fireEvent.click(screen.getByTestId("external-tts-save-button"));

    await waitFor(() => {
      expect(screen.getByTestId("external-tts-save-error")).toBeInTheDocument();
    });
  });

  it("shows verification error when API key is not returned as masked", async () => {
    mockSetTtsProviderApiKey.mockResolvedValueOnce(null);
    mockUpdateTtsProviderSettings.mockResolvedValueOnce({
      mode: "external",
      external: {
        endpoint: "https://example.test/v1/speech/synthesize",
        voiceName: "en-US-Ava:DragonHDLatestNeural",
        tokenApiKeyMasked: null,
      },
    });

    render(<ExternalTtsSettingsForm grouped={true} />);

    fireEvent.change(await screen.findByTestId("tts-token-api-key-input"), {
      target: { value: "test-token-key" },
    });
    fireEvent.click(screen.getByTestId("external-tts-save-button"));

    await waitFor(() => {
      expect(screen.getByTestId("external-tts-save-error")).toHaveTextContent(
        "Token API key could not be verified in settings storage",
      );
    });
  });
});
