import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { SettingContainer } from "../../ui/SettingContainer";
import { Dropdown, type DropdownOption } from "../../ui/Dropdown";
import { useSettings } from "../../../hooks/useSettings";

interface ExternalTtsVoiceSelectorProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

const DEFAULT_VOICE = "en-US-Ava:DragonHDLatestNeural";

export const ExternalTtsVoiceSelector: React.FC<
  ExternalTtsVoiceSelectorProps
> = ({ descriptionMode = "tooltip", grouped = false }) => {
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

        const storedVoice =
          providerSettings.external?.voiceName ?? DEFAULT_VOICE;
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

  const voiceOptions: DropdownOption[] = [
    {
      value: "en-US-Ava:DragonHDLatestNeural",
      label: t("settings.debug.ttsProvider.voice.options.ava"),
    },
    {
      value: "en-US-Andrew:DragonHDLatestNeural",
      label: t("settings.debug.ttsProvider.voice.options.andrew"),
    },
  ];

  return (
    <SettingContainer
      title={t("settings.debug.ttsProvider.voice.title")}
      description={t("settings.debug.ttsProvider.voice.description")}
      descriptionMode={descriptionMode}
      grouped={grouped}
    >
      <div data-testid="tts-external-voice-select">
        <Dropdown
          options={voiceOptions}
          selectedValue={voiceName}
          onSelect={handleChange}
        />
      </div>
    </SettingContainer>
  );
};
