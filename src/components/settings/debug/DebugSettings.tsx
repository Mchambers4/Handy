import React, { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { type } from "@tauri-apps/plugin-os";
import { toast } from "sonner";
import { z } from "zod";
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

const SETTINGS_EXPORT_SCHEMA = "handy_debug_settings_v1";
const DEFAULT_EXTERNAL_VOICE = "en-US-Ava:DragonHDLatestNeural";

const providerSettingsSchema = z.object({
  post_process_cleanup_enabled: z.boolean(),
  post_process_qa_enabled: z.boolean(),
  base_url: z.string().nullable(),
  model: z.string().nullable(),
  cleanup_prompt: z.string().min(1),
  qa_prompt: z.string().min(1),
  report_prompt: z.string().min(1),
});

const settingsTransferSchema = z.object({
  schema: z.literal(SETTINGS_EXPORT_SCHEMA),
  record_shortcut: z.string().min(1),
  start_hidden: z.boolean(),
  autostart_enabled: z.boolean(),
  auto_ai_pipeline_enabled: z.boolean().default(false),
  qa_notification_sound_enabled: z.boolean().default(false),
  mute_while_recording: z.boolean(),
  audio_feedback: z.boolean(),
  overlay_position: z.enum(["none", "top", "bottom"]),
  tts_enabled: z.boolean(),
  tts_provider_mode: z.enum(["internal", "external"]),
  external_voice: z.string().nullable(),
  tts_endpoint: z.string().nullable(),
  post_process_provider: z.string().min(1),
  providers: z.record(providerSettingsSchema),
});

type SettingsTransferPayload = z.infer<typeof settingsTransferSchema>;

export const DebugSettings: React.FC = () => {
  const { t } = useTranslation();
  const {
    settings,
    getSetting,
    updateSetting,
    updateBinding,
    getTtsProviderSettings,
    setPostProcessProvider,
    updatePostProcessBaseUrl,
    updatePostProcessModel,
    updateTtsProviderSettings,
    refreshSettings,
  } = useSettings();
  const [isExportingSettings, setIsExportingSettings] = useState(false);
  const [isImportingSettings, setIsImportingSettings] = useState(false);
  const [isSyncingSettings, setIsSyncingSettings] = useState(false);
  const importFileInputRef = useRef<HTMLInputElement | null>(null);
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

  const triggerImportDialog = () => {
    importFileInputRef.current?.click();
  };

  const buildSettingsTransferPayload = (): SettingsTransferPayload | null => {
    if (!settings) {
      return null;
    }

    const providerId = settings.post_process_provider_id ?? "internal";

    const providerIds = new Set<string>([
      ...(settings.post_process_providers ?? []).map((provider) => provider.id),
      ...Object.keys(settings.post_process_prompts_by_provider ?? {}),
      providerId,
    ]);

    const providers = Array.from(providerIds).reduce<
      SettingsTransferPayload["providers"]
    >((accumulator, nextProviderId) => {
      const providerPrompts =
        settings.post_process_prompts_by_provider?.[nextProviderId] ??
        (nextProviderId === providerId ? settings.post_process_prompts : []) ??
        [];
      const getPrompt = (id: "cleanup" | "qa" | "report") =>
        providerPrompts.find((prompt) => prompt.id === id)?.prompt ?? "";

      accumulator[nextProviderId] = {
        post_process_cleanup_enabled:
          settings.post_process_cleanup_enabled ?? false,
        post_process_qa_enabled: settings.post_process_qa_enabled ?? false,
        base_url:
          nextProviderId === "custom"
            ? ((settings.post_process_providers ?? []).find(
                (provider) => provider.id === "custom",
              )?.base_url ?? null)
            : null,
        model: settings.post_process_models?.[nextProviderId] ?? null,
        cleanup_prompt: getPrompt("cleanup"),
        qa_prompt: getPrompt("qa"),
        report_prompt: getPrompt("report"),
      };

      return accumulator;
    }, {});

    return {
      schema: SETTINGS_EXPORT_SCHEMA,
      record_shortcut:
        settings.bindings?.transcribe?.current_binding ??
        settings.bindings?.transcribe?.default_binding ??
        "",
      start_hidden: settings.start_hidden ?? false,
      autostart_enabled: settings.autostart_enabled ?? false,
      auto_ai_pipeline_enabled: settings.auto_ai_pipeline_enabled ?? false,
      qa_notification_sound_enabled:
        settings.qa_notification_sound_enabled ?? false,
      mute_while_recording: settings.mute_while_recording ?? false,
      audio_feedback: settings.audio_feedback ?? false,
      overlay_position: settings.overlay_position ?? "none",
      tts_enabled: settings.tts_enabled ?? false,
      tts_provider_mode: settings.tts_provider_mode ?? "internal",
      external_voice:
        settings.tts_external_voice_name ?? DEFAULT_EXTERNAL_VOICE,
      tts_endpoint: settings.tts_external_endpoint ?? null,
      post_process_provider: providerId,
      providers,
    };
  };

  const handleExportSettings = async () => {
    setIsExportingSettings(true);
    try {
      const payload = buildSettingsTransferPayload();
      if (!payload) {
        toast.error(t("settings.debug.settingsTransfer.exportError"));
        return;
      }

      const providerSettings = await getTtsProviderSettings();
      const payloadWithLiveTts = {
        ...payload,
        external_voice:
          providerSettings.external?.voiceName ?? DEFAULT_EXTERNAL_VOICE,
        tts_endpoint:
          providerSettings.external?.endpoint ?? payload.tts_endpoint,
      };

      await navigator.clipboard.writeText(
        JSON.stringify(payloadWithLiveTts, null, 2),
      );
      toast.success(t("settings.debug.settingsTransfer.exportSuccess"));
    } catch (error) {
      console.error("Failed to export debug settings:", error);
      toast.error(t("settings.debug.settingsTransfer.exportError"));
    } finally {
      setIsExportingSettings(false);
    }
  };

  const applyImportedSettings = async (payload: SettingsTransferPayload) => {
    await updateBinding("transcribe", payload.record_shortcut);
    await updateSetting("start_hidden", payload.start_hidden);
    await updateSetting("autostart_enabled", payload.autostart_enabled);
    await updateSetting(
      "auto_ai_pipeline_enabled",
      payload.auto_ai_pipeline_enabled,
    );
    await updateSetting(
      "qa_notification_sound_enabled",
      payload.qa_notification_sound_enabled,
    );
    await updateSetting("mute_while_recording", payload.mute_while_recording);
    await updateSetting("audio_feedback", payload.audio_feedback);
    await updateSetting("overlay_position", payload.overlay_position);
    await updateSetting("tts_enabled", payload.tts_enabled);

    await updateTtsProviderSettings({
      mode: payload.tts_provider_mode,
      endpoint: payload.tts_endpoint ?? "",
      voiceName: payload.external_voice,
    });

    const availableProviderIds = new Set(
      (settings?.post_process_providers ?? []).map((provider) => provider.id),
    );
    const providersToApply = Object.entries(payload.providers).filter(
      ([providerId]) => availableProviderIds.has(providerId),
    );

    if (providersToApply.length === 0) {
      throw new Error("No matching provider found for imported settings");
    }

    const activeProviderSettings =
      payload.providers[payload.post_process_provider] ??
      providersToApply[0][1];

    await updateSetting(
      "post_process_cleanup_enabled",
      activeProviderSettings.post_process_cleanup_enabled,
    );
    await updateSetting(
      "post_process_qa_enabled",
      activeProviderSettings.post_process_qa_enabled,
    );

    for (const [providerId, providerSettings] of providersToApply) {
      await setPostProcessProvider(providerId);

      if (providerId === "custom") {
        if (providerSettings.base_url) {
          await updatePostProcessBaseUrl(providerId, providerSettings.base_url);
        }
        if (providerSettings.model) {
          await updatePostProcessModel(providerId, providerSettings.model);
        }
      }

      await commands.updatePostProcessPrompt(
        "cleanup",
        "Cleanup",
        providerSettings.cleanup_prompt,
      );
      await commands.updatePostProcessPrompt(
        "qa",
        "Q&A",
        providerSettings.qa_prompt,
      );
      await commands.updatePostProcessPrompt(
        "report",
        "Report",
        providerSettings.report_prompt,
      );
    }

    const hasActiveProvider = availableProviderIds.has(
      payload.post_process_provider,
    );
    await setPostProcessProvider(
      hasActiveProvider
        ? payload.post_process_provider
        : providersToApply[0][0],
    );

    await refreshSettings();
  };

  const handleImportSettingsFile = async (
    event: React.ChangeEvent<HTMLInputElement>,
  ) => {
    const file = event.target.files?.[0] ?? null;
    if (!file) {
      return;
    }

    setIsImportingSettings(true);
    try {
      const fileContent = await file.text();
      const parsedPayload = settingsTransferSchema.parse(
        JSON.parse(fileContent),
      );
      await applyImportedSettings(parsedPayload);
      toast.success(t("settings.debug.settingsTransfer.importSuccess"));
    } catch (error) {
      console.error("Failed to import debug settings:", error);
      if (error instanceof z.ZodError || error instanceof SyntaxError) {
        toast.error(t("settings.debug.settingsTransfer.importInvalid"));
      } else {
        toast.error(t("settings.debug.settingsTransfer.importError"));
      }
    } finally {
      if (event.target) {
        event.target.value = "";
      }
      setIsImportingSettings(false);
    }
  };

  const handleSyncSettingsWithServer = async () => {
    setIsSyncingSettings(true);
    try {
      const promptsMetadataUrl = import.meta.env.BP_PROMPTS_METADATA_URL as
        | string
        | undefined;

      if (!promptsMetadataUrl) {
        toast.error(t("settings.debug.settingsTransfer.syncEnvMissing"));
        return;
      }

      const serverPayload = await invoke<{
        default_json_url: string;
        settings_json: string;
      }>("fetch_server_default_settings", {
        metadataUrl: promptsMetadataUrl,
      });

      const settingsPayload = settingsTransferSchema.parse(
        JSON.parse(serverPayload.settings_json),
      );

      await applyImportedSettings(settingsPayload);
      toast.success(
        t("settings.debug.settingsTransfer.syncSuccess", {
          url: serverPayload.default_json_url,
        }),
      );
    } catch (error) {
      console.error("Failed to sync settings from server:", error);
      if (error instanceof z.ZodError || error instanceof SyntaxError) {
        toast.error(t("settings.debug.settingsTransfer.syncInvalid"));
      } else {
        const reason =
          error instanceof Error
            ? error.message
            : typeof error === "string"
              ? error
              : JSON.stringify(error);
        toast.error(
          t("settings.debug.settingsTransfer.syncError", {
            reason,
          }),
        );
      }
    } finally {
      setIsSyncingSettings(false);
    }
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
        <Button size="sm" variant="secondary" onClick={handleReplayOnboarding}>
          {t("settings.debug.replayOnboarding")}
        </Button>
        <Button
          size="sm"
          variant="secondary"
          onClick={handleExportSettings}
          disabled={
            isExportingSettings || isImportingSettings || isSyncingSettings
          }
        >
          {t("settings.debug.settingsTransfer.exportButton")}
        </Button>
        <Button
          size="sm"
          variant="secondary"
          onClick={triggerImportDialog}
          disabled={
            isExportingSettings || isImportingSettings || isSyncingSettings
          }
        >
          {t("settings.debug.settingsTransfer.importButton")}
        </Button>
        <Button
          size="sm"
          variant="secondary"
          onClick={handleSyncSettingsWithServer}
          disabled={
            isExportingSettings || isImportingSettings || isSyncingSettings
          }
        >
          {t("settings.debug.settingsTransfer.syncButton")}
        </Button>
        <input
          ref={importFileInputRef}
          type="file"
          accept="application/json,.json"
          className="hidden"
          onChange={handleImportSettingsFile}
        />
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
