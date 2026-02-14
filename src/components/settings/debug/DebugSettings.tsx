import React from "react";
import { useTranslation } from "react-i18next";
import { type } from "@tauri-apps/plugin-os";
import { WordCorrectionThreshold } from "./WordCorrectionThreshold";
import { LogLevelSelector } from "./LogLevelSelector";
import { PasteDelay } from "./PasteDelay";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { Button } from "../../ui/Button";
import { AlwaysOnMicrophone } from "../AlwaysOnMicrophone";
import { SoundPicker } from "../SoundPicker";
import { ClamshellMicrophoneSelector } from "../ClamshellMicrophoneSelector";
import { ShortcutInput } from "../ShortcutInput";
import { UpdateChecksToggle } from "../UpdateChecksToggle";
import { PostProcessingToggle } from "../PostProcessingToggle";
import { useSettings } from "../../../hooks/useSettings";
import { LocalLlmHello } from "./LocalLlmHello";
import { TtsProviderModeSelector } from "./TtsProviderModeSelector";
import { ExternalTtsVoiceSelector } from "./ExternalTtsVoiceSelector";
import { ExternalTtsSettingsForm } from "./ExternalTtsSettingsForm";
import { commands } from "@/bindings";
import { REPLAY_ONBOARDING_EVENT } from "@/lib/constants/uiEvents";

export const DebugSettings: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting } = useSettings();
  const pushToTalk = getSetting("push_to_talk");
  const ttsProviderMode = getSetting("tts_provider_mode") ?? "internal";
  const isLinux = type() === "linux";
  const internalProvider = (getSetting("post_process_providers") || []).find(
    (provider) => provider.id === "internal",
  );
  const isInternalLlmAvailable = internalProvider?.available ?? false;

  const handleOpenRecordingsFolder = async () => {
    try {
      await commands.openRecordingsFolder();
    } catch (error) {
      console.error("Failed to open recordings folder:", error);
    }
  };

  const handleReplayOnboarding = () => {
    window.dispatchEvent(new Event(REPLAY_ONBOARDING_EVENT));
  };

  return (
    <div className="max-w-3xl w-full mx-auto space-y-6">
      <SettingsGroup title={t("settings.debug.title")}>
        <LogLevelSelector grouped={true} />
        <UpdateChecksToggle descriptionMode="tooltip" grouped={true} />
        <PostProcessingToggle descriptionMode="tooltip" grouped={true} />
        <TtsProviderModeSelector descriptionMode="tooltip" grouped={true} />
        {ttsProviderMode === "external" ? (
          <ExternalTtsVoiceSelector descriptionMode="tooltip" grouped={true} />
        ) : null}
        {ttsProviderMode === "external" ? (
          <ExternalTtsSettingsForm descriptionMode="tooltip" grouped={true} />
        ) : null}
        <SoundPicker
          label={t("settings.debug.soundTheme.label")}
          description={t("settings.debug.soundTheme.description")}
        />
        <WordCorrectionThreshold descriptionMode="tooltip" grouped={true} />
        <PasteDelay descriptionMode="tooltip" grouped={true} />
        <AlwaysOnMicrophone descriptionMode="tooltip" grouped={true} />
        <ClamshellMicrophoneSelector descriptionMode="tooltip" grouped={true} />
        {isInternalLlmAvailable ? <LocalLlmHello /> : null}
        <Button
          size="sm"
          variant="secondary"
          onClick={handleOpenRecordingsFolder}
        >
          {t("settings.history.openFolder")}
        </Button>
        <Button
          size="sm"
          variant="secondary"
          onClick={handleReplayOnboarding}
        >
          {t("settings.debug.replayOnboarding")}
        </Button>
        {/* Cancel shortcut is disabled on Linux due to instability with dynamic shortcut registration */}
        {!isLinux && (
          <ShortcutInput
            shortcutId="cancel"
            grouped={true}
            disabled={pushToTalk}
          />
        )}
      </SettingsGroup>
    </div>
  );
};
