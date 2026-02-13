import { useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";

type TtsModelInfo = {
  id: string;
  display_name: string;
  language: string;
  installed: boolean;
  downloading: boolean;
  download_url?: string | null;
};

type TtsSettingsState = {
  tts_enabled: boolean;
  selected_model_id: string | null;
  model_unload_timeout_seconds: number | null;
};

export const useTtsModels = () => {
  const fetchModels = useCallback(async () => {
    return invoke<TtsModelInfo[]>("list_tts_models");
  }, []);

  const fetchSettings = useCallback(async () => {
    return invoke<TtsSettingsState>("get_tts_settings");
  }, []);

  const selectModel = useCallback(async (modelId: string) => {
    return invoke<void>("select_tts_model", { modelId });
  }, []);

  const downloadModel = useCallback(async (modelId: string) => {
    return invoke<void>("download_tts_model", { modelId });
  }, []);

  const updateSettings = useCallback(
    async (ttsEnabled?: boolean, modelUnloadTimeoutSeconds?: number) => {
      return invoke<TtsSettingsState>("update_tts_settings", {
        ttsEnabled: ttsEnabled ?? null,
        modelUnloadTimeoutSeconds: modelUnloadTimeoutSeconds ?? null,
      });
    },
    [],
  );

  return {
    fetchModels,
    fetchSettings,
    selectModel,
    downloadModel,
    updateSettings,
  };
};
