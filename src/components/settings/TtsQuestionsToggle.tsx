import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useSettings } from "../../hooks/useSettings";

interface TtsQuestionsToggleProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const TtsQuestionsToggle: React.FC<TtsQuestionsToggleProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();

    const ttsQuestionsEnabled = getSetting("tts_enabled") || false;

    return (
      <ToggleSwitch
        checked={ttsQuestionsEnabled}
        onChange={(enabled) => updateSetting("tts_enabled", enabled)}
        isUpdating={isUpdating("tts_enabled")}
        label={t("settings.sound.ttsQuestions.label")}
        description={t("settings.sound.ttsQuestions.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  },
);
