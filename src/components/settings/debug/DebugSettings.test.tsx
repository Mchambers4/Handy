import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { DebugSettings } from "./DebugSettings";
import { REPLAY_ONBOARDING_EVENT } from "@/lib/constants/uiEvents";

const mockGetTtsProviderSettings = vi.fn();
const mockUpdateTtsProviderSettings = vi.fn();
const mockRefreshSettings = vi.fn();
const mockUpdateSetting = vi.fn();
const mockUpdateBinding = vi.fn();
const mockSetPostProcessProvider = vi.fn();
let mockProviderMode: "internal" | "external" = "internal";

vi.mock("@tauri-apps/plugin-os", () => ({
  type: () => "windows",
}));

vi.mock("@/bindings", () => ({
  commands: {
    openRecordingsFolder: vi.fn(),
  },
}));

vi.mock("../../../hooks/useSettings", () => ({
  useSettings: () => ({
    getSetting: (key: string) => {
      if (key === "push_to_talk") {
        return false;
      }
      if (key === "post_process_providers") {
        return [{ id: "internal", available: true }];
      }
      if (key === "tts_provider_mode") {
        return mockProviderMode;
      }
      return undefined;
    },
    getTtsProviderSettings: mockGetTtsProviderSettings,
    updateTtsProviderSettings: mockUpdateTtsProviderSettings,
    refreshSettings: mockRefreshSettings,
    updateSetting: mockUpdateSetting,
    updateBinding: mockUpdateBinding,
    setPostProcessProvider: mockSetPostProcessProvider,
    settings: null,
  }),
}));

vi.mock("./WordCorrectionThreshold", () => ({
  WordCorrectionThreshold: () => (
    <div data-testid="word-correction-threshold" />
  ),
}));
vi.mock("./LogLevelSelector", () => ({
  LogLevelSelector: () => <div data-testid="log-level-selector" />,
}));
vi.mock("./PasteDelay", () => ({
  PasteDelay: () => <div data-testid="paste-delay" />,
}));
vi.mock("../AlwaysOnMicrophone", () => ({
  AlwaysOnMicrophone: () => <div data-testid="always-on-mic" />,
}));
vi.mock("../SoundPicker", () => ({
  SoundPicker: () => <div data-testid="sound-picker" />,
}));
vi.mock("../ClamshellMicrophoneSelector", () => ({
  ClamshellMicrophoneSelector: () => <div data-testid="clamshell-mic" />,
}));
vi.mock("../ShortcutInput", () => ({
  ShortcutInput: () => <div data-testid="shortcut-input" />,
}));
vi.mock("../UpdateChecksToggle", () => ({
  UpdateChecksToggle: () => <div data-testid="update-checks-toggle" />,
}));
vi.mock("../PostProcessingToggle", () => ({
  PostProcessingToggle: () => <div data-testid="post-processing-toggle" />,
}));
vi.mock("./LocalLlmHello", () => ({
  LocalLlmHello: () => <div data-testid="local-llm-hello" />,
}));
vi.mock("./ExternalTtsSettingsForm", () => ({
  ExternalTtsSettingsForm: () => (
    <div data-testid="external-tts-settings-form" />
  ),
}));
vi.mock("./ExternalTtsVoiceSelector", () => ({
  ExternalTtsVoiceSelector: () => (
    <div data-testid="external-tts-voice-selector" />
  ),
}));

describe("DebugSettings TTS provider selector", () => {
  beforeEach(() => {
    mockGetTtsProviderSettings.mockReset();
    mockUpdateTtsProviderSettings.mockReset();
    mockRefreshSettings.mockReset();
    mockUpdateSetting.mockReset();
    mockUpdateBinding.mockReset();
    mockSetPostProcessProvider.mockReset();

    mockGetTtsProviderSettings.mockResolvedValue({
      mode: "internal",
      external: null,
    });
    mockUpdateTtsProviderSettings.mockResolvedValue({
      mode: "external",
      external: null,
    });
    mockRefreshSettings.mockResolvedValue(undefined);
    mockProviderMode = "internal";
  });

  it("renders provider selector in debug settings", async () => {
    render(<DebugSettings />);

    await waitFor(() => {
      expect(
        screen.getByTestId("tts-provider-mode-select"),
      ).toBeInTheDocument();
    });
  });

  it("updates provider mode when selection changes", async () => {
    render(<DebugSettings />);

    const select = await screen.findByTestId("tts-provider-mode-select");
    const trigger = within(select).getByRole("button");
    fireEvent.click(trigger);
    fireEvent.click(screen.getByRole("button", { name: /external/i }));

    await waitFor(() => {
      expect(mockUpdateTtsProviderSettings).toHaveBeenCalledWith({
        mode: "external",
      });
    });
    expect(mockRefreshSettings).toHaveBeenCalled();
  });

  it("hides external settings form when provider mode is internal", async () => {
    mockProviderMode = "internal";

    render(<DebugSettings />);

    await waitFor(() => {
      expect(
        screen.queryByTestId("external-tts-settings-form"),
      ).not.toBeInTheDocument();
      expect(
        screen.queryByTestId("external-tts-voice-selector"),
      ).not.toBeInTheDocument();
    });
  });

  it("shows external settings form when provider mode is external", async () => {
    mockProviderMode = "external";

    render(<DebugSettings />);

    await waitFor(() => {
      expect(
        screen.getByTestId("external-tts-settings-form"),
      ).toBeInTheDocument();
      expect(
        screen.getByTestId("external-tts-voice-selector"),
      ).toBeInTheDocument();
    });
  });

  it("dispatches replay onboarding event from debug action", () => {
    const dispatchSpy = vi.spyOn(window, "dispatchEvent");

    render(<DebugSettings />);

    fireEvent.click(
      screen.getByRole("button", { name: "settings.debug.replayOnboarding" }),
    );

    expect(dispatchSpy).toHaveBeenCalledWith(expect.any(Event));
    const lastCall = dispatchSpy.mock.calls[dispatchSpy.mock.calls.length - 1];
    const eventArg = lastCall?.[0];
    expect(eventArg?.type).toBe(REPLAY_ONBOARDING_EVENT);
  });

  it("renders settings transfer actions", () => {
    render(<DebugSettings />);

    expect(
      screen.getByRole("button", {
        name: "settings.debug.settingsTransfer.exportButton",
      }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", {
        name: "settings.debug.settingsTransfer.importButton",
      }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", {
        name: "settings.debug.settingsTransfer.syncButton",
      }),
    ).toBeInTheDocument();
  });
});
