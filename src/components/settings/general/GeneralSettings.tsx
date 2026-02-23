import React from "react";
import { useTranslation } from "react-i18next";
import { MicrophoneSelector } from "../MicrophoneSelector";
import { ShortcutInput } from "../ShortcutInput";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { OutputDeviceSelector } from "../OutputDeviceSelector";
import { AudioFeedback } from "../AudioFeedback";
import { TtsQuestionsToggle } from "../TtsQuestionsToggle";
import { QaNotificationSoundToggle } from "../QaNotificationSoundToggle";
import { AutoAiPipelineToggle } from "../AutoAiPipelineToggle";
import { useSettings } from "../../../hooks/useSettings";
import { VolumeSlider } from "../VolumeSlider";
import { MuteWhileRecording } from "../MuteWhileRecording";
import { ShowOverlay } from "../ShowOverlay";
import { CustomWords } from "../CustomWords";
import { StartHidden } from "../StartHidden";
import { AutostartToggle } from "../AutostartToggle";
import { UserIdentitySettings } from "../UserIdentitySettings";
import { ProcessingModeToggle } from "../ProcessingModeToggle";
import { CollapsibleSettingsSection } from "./CollapsibleSettingsSection";

export const GeneralSettings: React.FC = () => {
  const { t } = useTranslation();
  const { audioFeedbackEnabled } = useSettings();

  return (
    <div className="max-w-3xl w-full mx-auto space-y-6">
      <SettingsGroup title={t("settings.general.identity.title")}>
        <UserIdentitySettings />
      </SettingsGroup>

      <SettingsGroup title={t("settings.general.sections.activation")}>
        <ShortcutInput shortcutId="transcribe" grouped={true} />
        <StartHidden descriptionMode="tooltip" grouped={true} />
        <AutostartToggle descriptionMode="tooltip" grouped={true} />
      </SettingsGroup>

      <SettingsGroup title={t("settings.general.sections.recording")}>
        <MicrophoneSelector descriptionMode="tooltip" grouped={true} />
        <MuteWhileRecording descriptionMode="tooltip" grouped={true} />
        <AudioFeedback descriptionMode="tooltip" grouped={true} />
        <ShowOverlay descriptionMode="tooltip" grouped={true} />
      </SettingsGroup>

      <SettingsGroup title={t("settings.general.sections.review")}>
        <AutoAiPipelineToggle descriptionMode="tooltip" grouped={true} />
        <TtsQuestionsToggle descriptionMode="tooltip" grouped={true} />
        <QaNotificationSoundToggle descriptionMode="tooltip" grouped={true} />
        <OutputDeviceSelector
          descriptionMode="tooltip"
          grouped={true}
          disabled={!audioFeedbackEnabled}
        />
        <VolumeSlider disabled={!audioFeedbackEnabled} />
      </SettingsGroup>

      <CollapsibleSettingsSection
        title={t("settings.general.sections.vocabulary")}
      >
        <CustomWords descriptionMode="tooltip" grouped />
      </CollapsibleSettingsSection>

      <CollapsibleSettingsSection title={t("settings.general.sections.advanced")}>
        <ProcessingModeToggle descriptionMode="tooltip" grouped={true} />
      </CollapsibleSettingsSection>
    </div>
  );
};
