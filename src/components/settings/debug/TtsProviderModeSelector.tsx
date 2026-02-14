import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { SettingContainer } from "../../ui/SettingContainer";
import { useSettings } from "../../../hooks/useSettings";
import type { TtsProviderMode } from "@/lib/types";

interface TtsProviderModeSelectorProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const TtsProviderModeSelector: React.FC<TtsProviderModeSelectorProps> = ({
  descriptionMode = "tooltip",
  grouped = false,
}) => {
  const { t } = useTranslation();
  const { getSetting, getTtsProviderSettings, updateTtsProviderSettings, refreshSettings } =
    useSettings();
  const [mode, setMode] = useState<TtsProviderMode>(
    (getSetting("tts_provider_mode") as TtsProviderMode | undefined) ?? "internal",
  );

  useEffect(() => {
    let cancelled = false;

    getTtsProviderSettings()
      .then((providerSettings) => {
        if (!cancelled) {
          setMode(providerSettings.mode);
        }
      })
      .catch((error) => {
        console.error("Failed to load TTS provider settings:", error);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  const handleChange = async (nextMode: TtsProviderMode) => {
    setMode(nextMode);
    try {
      await updateTtsProviderSettings({ mode: nextMode });
      await refreshSettings();
    } catch (error) {
      console.error("Failed to update TTS provider mode:", error);
    }
  };

  return (
    <SettingContainer
      title={t("settings.debug.ttsProvider.title")}
      description={t("settings.debug.ttsProvider.description")}
      descriptionMode={descriptionMode}
      grouped={grouped}
    >
      <label className="text-sm text-gray-300" htmlFor="tts-provider-mode">
        {t("settings.debug.ttsProvider.modeLabel")}
      </label>
      <select
        id="tts-provider-mode"
        data-testid="tts-provider-mode-select"
        className="mt-2 w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm text-zinc-100"
        value={mode}
        onChange={(event) => handleChange(event.target.value as TtsProviderMode)}
      >
        <option value="internal">
          {t("settings.debug.ttsProvider.mode.internal")}
        </option>
        <option value="external">
          {t("settings.debug.ttsProvider.mode.external")}
        </option>
      </select>
    </SettingContainer>
  );
};
