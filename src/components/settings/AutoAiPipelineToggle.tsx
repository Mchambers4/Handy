import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useSettings } from "../../hooks/useSettings";

interface AutoAiPipelineToggleProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const AutoAiPipelineToggle: React.FC<AutoAiPipelineToggleProps> =
  React.memo(({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();

    const autoAiPipelineEnabled =
      getSetting("auto_ai_pipeline_enabled") ?? false;

    return (
      <ToggleSwitch
        checked={autoAiPipelineEnabled}
        onChange={(enabled) =>
          updateSetting("auto_ai_pipeline_enabled", enabled)
        }
        isUpdating={isUpdating("auto_ai_pipeline_enabled")}
        label={t("settings.sound.autoAiPipeline.label")}
        description={t("settings.sound.autoAiPipeline.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  });
