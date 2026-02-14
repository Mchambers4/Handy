import { useEffect } from "react";
import { useSettingsStore } from "../stores/settingsStore";
import type { AppSettings as Settings, AudioDevice } from "@/bindings";
import { commands } from "@/bindings";
import type {
  TtsProviderMode,
  TtsProviderSettings,
} from "@/lib/types";

interface UseSettingsReturn {
  // State
  settings: Settings | null;
  isLoading: boolean;
  isUpdating: (key: string) => boolean;
  audioDevices: AudioDevice[];
  outputDevices: AudioDevice[];
  audioFeedbackEnabled: boolean;
  postProcessModelOptions: Record<string, string[]>;

  // Actions
  updateSetting: <K extends keyof Settings>(
    key: K,
    value: Settings[K],
  ) => Promise<void>;
  resetSetting: (key: keyof Settings) => Promise<void>;
  refreshSettings: () => Promise<void>;
  refreshAudioDevices: () => Promise<void>;
  refreshOutputDevices: () => Promise<void>;

  // Binding-specific actions
  updateBinding: (id: string, binding: string) => Promise<void>;
  resetBinding: (id: string) => Promise<void>;

  // Convenience getters
  getSetting: <K extends keyof Settings>(key: K) => Settings[K] | undefined;

  // Post-processing helpers
  setPostProcessProvider: (providerId: string) => Promise<void>;
  updatePostProcessBaseUrl: (
    providerId: string,
    baseUrl: string,
  ) => Promise<void>;
  updatePostProcessApiKey: (
    providerId: string,
    apiKey: string,
  ) => Promise<void>;
  updatePostProcessModel: (providerId: string, model: string) => Promise<void>;
  fetchPostProcessModels: (providerId: string) => Promise<string[]>;

  // External TTS provider helpers
  getTtsProviderSettings: () => Promise<TtsProviderSettings>;
  setTtsProviderApiKey: (apiKey: string) => Promise<string>;
  updateTtsProviderSettings: (payload: {
    mode?: TtsProviderMode;
    endpoint?: string;
    voiceName?: string | null;
    tokenApiKey?: string;
  }) => Promise<TtsProviderSettings>;
}

export const useSettings = (): UseSettingsReturn => {
  const store = useSettingsStore();

  // Initialize on first mount
  useEffect(() => {
    if (store.isLoading) {
      store.initialize();
    }
  }, [store.initialize, store.isLoading]);

  return {
    settings: store.settings,
    isLoading: store.isLoading,
    isUpdating: store.isUpdatingKey,
    audioDevices: store.audioDevices,
    outputDevices: store.outputDevices,
    audioFeedbackEnabled: store.settings?.audio_feedback || false,
    postProcessModelOptions: store.postProcessModelOptions,
    updateSetting: store.updateSetting,
    resetSetting: store.resetSetting,
    refreshSettings: store.refreshSettings,
    refreshAudioDevices: store.refreshAudioDevices,
    refreshOutputDevices: store.refreshOutputDevices,
    updateBinding: store.updateBinding,
    resetBinding: store.resetBinding,
    getSetting: store.getSetting,
    setPostProcessProvider: store.setPostProcessProvider,
    updatePostProcessBaseUrl: store.updatePostProcessBaseUrl,
    updatePostProcessApiKey: store.updatePostProcessApiKey,
    updatePostProcessModel: store.updatePostProcessModel,
    fetchPostProcessModels: store.fetchPostProcessModels,
    getTtsProviderSettings: async () => {
      const response = await commands.getTtsProviderSettings();
      if (response.status === "error") {
        throw new Error(response.error);
      }

      return {
        mode: response.data.mode as TtsProviderMode,
        external: response.data.external
          ? {
              endpoint:
                response.data.external.tts_endpoint
                ?? response.data.external.token_endpoint
                ?? "",
              voiceName: response.data.external.voice_name ?? null,
              tokenApiKeyMasked:
                response.data.external.token_api_key_masked ?? null,
            }
          : null,
      };
    },
    setTtsProviderApiKey: async (apiKey: string) => {
      const response = await commands.setTtsProviderApiKey(apiKey);
      if (response.status === "error") {
        throw new Error(response.error);
      }

      return response.data;
    },
    updateTtsProviderSettings: async (payload) => {
      const response = await commands.updateTtsProviderSettings(
        payload.mode ?? null,
        null,
        payload.endpoint ?? null,
        payload.voiceName ?? null,
        payload.tokenApiKey ?? null,
      );
      if (response.status === "error") {
        throw new Error(response.error);
      }

      return {
        mode: response.data.mode as TtsProviderMode,
        external: response.data.external
          ? {
              endpoint:
                response.data.external.tts_endpoint
                ?? response.data.external.token_endpoint
                ?? "",
              voiceName: response.data.external.voice_name ?? null,
              tokenApiKeyMasked:
                response.data.external.token_api_key_masked ?? null,
            }
          : null,
      };
    },
  };
};
