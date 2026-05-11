import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { toast } from "sonner";
import { z } from "zod";
import { useSettings } from "@/hooks/useSettings";
import { useSettingsStore } from "@/stores/settingsStore";
import { commands } from "@/bindings";
import { Button } from "@/components/ui/Button";
import { SettingsGroup } from "@/components/ui/SettingsGroup";
import { UserIdentitySettings } from "@/components/settings/UserIdentitySettings";
import type { InstallModelBundleResponse } from "@/lib/types";
import OnboardingFlow from "./OnboardingFlow";

const SETTINGS_EXPORT_SCHEMA = "handy_debug_settings_v1";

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

const SETTINGS_SYNC_LOG_PREFIX = "[onboarding:settings-sync]";

interface BootGateProps {
  onComplete: () => void;
  onBack?: () => void;
  apiKey: string | null;
  requiresProvisioning?: boolean;
  allowProvisioningSkip?: boolean;
}

const BootGate: React.FC<BootGateProps> = ({
  onComplete,
  onBack,
  apiKey,
  requiresProvisioning = false,
  allowProvisioningSkip = false,
}) => {
  const { t } = useTranslation();
  const [bundleInstalled, setBundleInstalled] = useState(false);
  const [bundleResponse, setBundleResponse] =
    useState<InstallModelBundleResponse | null>(null);
  const [isFinishingOnboarding, setIsFinishingOnboarding] = useState(false);
  const [installRequested, setInstallRequested] = useState(false);
  const { settings } = useSettings();

  const hasRequiredIdentity = [
    settings?.username,
    settings?.rank,
    settings?.agency,
    settings?.jurisdiction,
  ].every((value) => typeof value === "string" && value.trim().length > 0);
  const mustInstallBundle = requiresProvisioning && !allowProvisioningSkip;
  const shouldInstallBundle =
    requiresProvisioning &&
    !bundleInstalled &&
    (mustInstallBundle || installRequested);
  const shouldRenderModelBundleStep =
    requiresProvisioning && (mustInstallBundle || installRequested);
  const showOptionalDownloadButton =
    requiresProvisioning &&
    allowProvisioningSkip &&
    !installRequested &&
    !bundleInstalled;
  const bundleInstallInFlight = shouldInstallBundle;
  const canAdvance =
    hasRequiredIdentity && !isFinishingOnboarding && !bundleInstallInFlight;

  const logSyncInfo = useCallback(
    (message: string, extra?: Record<string, unknown>) => {
      console.info(`${SETTINGS_SYNC_LOG_PREFIX} ${message}`, {
        correlationId: bundleResponse?.correlationId ?? null,
        version: bundleResponse?.version ?? null,
        ...extra,
      });
    },
    [bundleResponse?.correlationId, bundleResponse?.version],
  );

  const logSyncError = useCallback(
    (message: string, extra?: Record<string, unknown>) => {
      console.error(`${SETTINGS_SYNC_LOG_PREFIX} ${message}`, {
        correlationId: bundleResponse?.correlationId ?? null,
        version: bundleResponse?.version ?? null,
        ...extra,
      });
    },
    [bundleResponse?.correlationId, bundleResponse?.version],
  );

  const handleBundleSuccess = useCallback(
    (response: InstallModelBundleResponse) => {
      setBundleInstalled(true);
      setBundleResponse(response);
    },
    [],
  );

  const applyImportedSettings = useCallback(
    async (payload: SettingsTransferPayload) => {
      if (!settings) {
        throw new Error("Settings not loaded");
      }

      const settingsStore = useSettingsStore.getState();

      await settingsStore.updateBinding("transcribe", payload.record_shortcut);
      await settingsStore.updateSetting("start_hidden", payload.start_hidden);
      await settingsStore.updateSetting(
        "autostart_enabled",
        payload.autostart_enabled,
      );
      await settingsStore.updateSetting(
        "mute_while_recording",
        payload.mute_while_recording,
      );
      await settingsStore.updateSetting(
        "audio_feedback",
        payload.audio_feedback,
      );
      await settingsStore.updateSetting(
        "overlay_position",
        payload.overlay_position,
      );
      await settingsStore.updateSetting("tts_enabled", payload.tts_enabled);

      await commands.updateTtsProviderSettings(
        payload.tts_provider_mode,
        null,
        payload.tts_endpoint ?? null,
        payload.external_voice,
        null,
      );

      const availableProviderIds = new Set(
        (settings.post_process_providers ?? []).map((provider) => provider.id),
      );
      const providersToApply = Object.entries(payload.providers).filter(
        ([providerId]) => availableProviderIds.has(providerId),
      );

      if (providersToApply.length === 0) {
        throw new Error("No matching provider found for synced settings");
      }

      const activeProviderSettings =
        payload.providers[payload.post_process_provider] ??
        providersToApply[0][1];

      await settingsStore.updateSetting(
        "post_process_cleanup_enabled",
        activeProviderSettings.post_process_cleanup_enabled,
      );
      await settingsStore.updateSetting(
        "post_process_qa_enabled",
        activeProviderSettings.post_process_qa_enabled,
      );

      for (const [providerId, providerSettings] of providersToApply) {
        await settingsStore.setPostProcessProvider(providerId);

        if (providerId === "custom") {
          if (providerSettings.base_url) {
            await settingsStore.updatePostProcessBaseUrl(
              providerId,
              providerSettings.base_url,
            );
          }
          if (providerSettings.model) {
            await settingsStore.updatePostProcessModel(
              providerId,
              providerSettings.model,
            );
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
      await settingsStore.setPostProcessProvider(
        hasActiveProvider
          ? payload.post_process_provider
          : providersToApply[0][0],
      );

      await settingsStore.refreshSettings();
    },
    [settings],
  );

  const syncSettingsWithServer = useCallback(async () => {
    const promptsMetadataUrl = import.meta.env.BP_PROMPTS_METADATA_URL as
      | string
      | undefined;

    if (!promptsMetadataUrl) {
      logSyncInfo("sync skipped: BP_PROMPTS_METADATA_URL missing");
      throw new Error(t("settings.debug.settingsTransfer.syncEnvMissing"));
    }

    logSyncInfo("sync started", {
      metadataHost: (() => {
        try {
          return new URL(promptsMetadataUrl).host;
        } catch {
          return null;
        }
      })(),
    });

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
    logSyncInfo("sync success", {
      defaultJsonUrl: serverPayload.default_json_url,
      providerCount: Object.keys(settingsPayload.providers).length,
    });
  }, [applyImportedSettings, logSyncInfo, t]);

  const handleContinue = useCallback(async () => {
    if (!hasRequiredIdentity || isFinishingOnboarding) {
      return;
    }

    if (mustInstallBundle && !bundleInstalled) {
      setInstallRequested(true);
      return;
    }

    setIsFinishingOnboarding(true);

    try {
      await syncSettingsWithServer();
      onComplete();
    } catch (error) {
      logSyncError("sync failed", {
        message: error instanceof Error ? error.message : String(error),
      });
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
      onComplete();
    } finally {
      setIsFinishingOnboarding(false);
    }
  }, [
    bundleInstalled,
    hasRequiredIdentity,
    isFinishingOnboarding,
    logSyncError,
    mustInstallBundle,
    onComplete,
    syncSettingsWithServer,
    t,
  ]);

  return (
    <div className="h-screen w-screen flex flex-col items-center justify-center p-6 gap-6">
      <div className="max-w-xl w-full flex flex-col gap-4">
        <div className="text-center">
          <h2 className="text-2xl font-semibold text-text">
            {t("bootProvisioning.title")}
          </h2>
          <p className="mt-2 text-text/70">{t("bootProvisioning.subtitle")}</p>
          <p className="mt-1 text-text/70">
            {t("bootProvisioning.preparingTools")}
          </p>
        </div>

        <SettingsGroup title={t("bootProvisioning.confirmIdentityTitle")}>
          <p className="text-sm text-text/70 px-3 pt-1 pb-2">
            {t("bootProvisioning.confirmIdentityDescription")}
          </p>
          <UserIdentitySettings tooltipInTabOrder={false} />
        </SettingsGroup>

        <div className="flex justify-between items-center">
          <div>
            {onBack ? (
              <Button size="md" variant="secondary" onClick={onBack}>
                {t("onboarding.partnerKey.back")}
              </Button>
            ) : null}
          </div>
          <div className="flex items-center gap-2">
            {showOptionalDownloadButton ? (
              <Button
                size="md"
                variant="secondary"
                onClick={() => setInstallRequested(true)}
              >
                {t("bootProvisioning.download")}
              </Button>
            ) : null}
            <Button
              size="md"
              variant="primary"
              onClick={() => {
                void handleContinue();
              }}
              disabled={!canAdvance}
            >
              {t("bootProvisioning.continue")}
            </Button>
          </div>
        </div>

        {shouldRenderModelBundleStep ? (
          <OnboardingFlow
            enabled={shouldInstallBundle}
            apiKey={apiKey}
            onBackToKey={onBack}
            onSuccess={handleBundleSuccess}
          />
        ) : null}
      </div>
    </div>
  );
};

export default BootGate;
