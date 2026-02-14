import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { SettingContainer } from "../../ui/SettingContainer";
import { useSettings } from "../../../hooks/useSettings";

interface ExternalTtsVoiceSelectorProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

const DEFAULT_VOICE = "en-US-Ava:DragonHDLatestNeural";

export const ExternalTtsVoiceSelector: React.FC<ExternalTtsVoiceSelectorProps> = ({
  descriptionMode = "tooltip",
  grouped = false,
}) => {
  const { t } = useTranslation();
  const { getTtsProviderSettings, updateTtsProviderSettings } = useSettings();
  const [voiceName, setVoiceName] = useState(DEFAULT_VOICE);

  useEffect(() => {
    let cancelled = false;

    getTtsProviderSettings()
      .then((providerSettings) => {
        if (cancelled) {
          return;
        }

        const storedVoice = providerSettings.external?.voiceName ?? DEFAULT_VOICE;
        setVoiceName(storedVoice);
      })
      .catch((error) => {
        console.error("Failed to load external TTS voice settings:", error);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  const handleChange = async (nextVoice: string) => {
    setVoiceName(nextVoice);
    try {
      await updateTtsProviderSettings({ voiceName: nextVoice });
    } catch (error) {
      console.error("Failed to update external TTS voice settings:", error);
    }
  };

  return (
    <SettingContainer
      title={t("settings.debug.ttsProvider.voice.title")}
      description={t("settings.debug.ttsProvider.voice.description")}
      descriptionMode={descriptionMode}
      grouped={grouped}
    >
      <label className="text-sm text-gray-300" htmlFor="tts-external-voice-name">
        {t("settings.debug.ttsProvider.voice.label")}
      </label>
      <select
        id="tts-external-voice-name"
        data-testid="tts-external-voice-select"
        className="mt-2 w-full rounded-md border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm text-zinc-100"
        value={voiceName}
        onChange={(event) => handleChange(event.target.value)}
      >
        <option value="en-US-Ava:DragonHDLatestNeural">
          {t("settings.debug.ttsProvider.voice.options.ava")}
        </option>
        <option value="en-US-Andrew:DragonHDLatestNeural">
          {t("settings.debug.ttsProvider.voice.options.andrew")}
        </option>
      </select>
    </SettingContainer>
  );
};
