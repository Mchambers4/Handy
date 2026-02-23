import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useSettings } from "../../hooks/useSettings";

interface QaNotificationSoundToggleProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const QaNotificationSoundToggle: React.FC<QaNotificationSoundToggleProps> =
  React.memo(({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();

    const qaNotificationSoundEnabled =
      getSetting("qa_notification_sound_enabled") ?? false;

    return (
      <ToggleSwitch
        checked={qaNotificationSoundEnabled}
        onChange={(enabled) =>
          updateSetting("qa_notification_sound_enabled", enabled)
        }
        isUpdating={isUpdating("qa_notification_sound_enabled")}
        label={t("settings.sound.qaNotificationSound.label")}
        description={t("settings.sound.qaNotificationSound.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  });
