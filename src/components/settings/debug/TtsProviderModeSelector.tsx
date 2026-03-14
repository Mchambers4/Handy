import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { SettingContainer } from "../../ui/SettingContainer";
import { Dropdown, type DropdownOption } from "../../ui/Dropdown";
import { useSettings } from "../../../hooks/useSettings";
import type { TtsProviderMode } from "@/lib/types";

interface TtsProviderModeSelectorProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const TtsProviderModeSelector: React.FC<
  TtsProviderModeSelectorProps
> = ({ descriptionMode = "tooltip", grouped = false }) => {
  const { t } = useTranslation();
  const {
    getSetting,
    getTtsProviderSettings,
    updateTtsProviderSettings,
    refreshSettings,
  } = useSettings();
  const [mode, setMode] = useState<TtsProviderMode>(
    (getSetting("tts_provider_mode") as TtsProviderMode | undefined) ??
      "internal",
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

  const modeOptions: DropdownOption[] = [
    {
      value: "internal",
      label: t("settings.debug.ttsProvider.mode.internal"),
    },
    {
      value: "external",
      label: t("settings.debug.ttsProvider.mode.external"),
    },
  ];

  return (
    <SettingContainer
      title={t("settings.debug.ttsProvider.title")}
      description={t("settings.debug.ttsProvider.description")}
      descriptionMode={descriptionMode}
      grouped={grouped}
    >
      <div data-testid="tts-provider-mode-select">
        <Dropdown
          options={modeOptions}
          selectedValue={mode}
          onSelect={(value) => handleChange(value as TtsProviderMode)}
        />
      </div>
    </SettingContainer>
  );
};
