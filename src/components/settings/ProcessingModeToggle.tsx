import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { SettingContainer } from "../ui/SettingContainer";
import { useSettings } from "../../hooks/useSettings";
import type { TtsProviderMode } from "@/lib/types";
import { ApiKeyField } from "./PostProcessingSettingsApi/ApiKeyField";

interface ProcessingModeToggleProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

const LOCAL_POST_PROCESS_PROVIDER_ID = "internal";
const AGENCY_POST_PROCESS_PROVIDER_ID = "custom";

export const ProcessingModeToggle: React.FC<ProcessingModeToggleProps> =
  React.memo(({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const {
      getSetting,
      isUpdating,
      setPostProcessProvider,
      updatePostProcessApiKey,
      updateTtsProviderSettings,
      refreshSettings,
    } = useSettings();
    const [isApplying, setIsApplying] = useState(false);

    const postProcessProviderId = getSetting("post_process_provider_id");
    const ttsProviderMode =
      (getSetting("tts_provider_mode") as TtsProviderMode | undefined) ??
      "internal";
    const agencyApiKey =
      getSetting("post_process_api_keys")?.[AGENCY_POST_PROCESS_PROVIDER_ID] ??
      "";
    const isAgencyApiKeyUpdating = isUpdating(
      `post_process_api_key:${AGENCY_POST_PROCESS_PROVIDER_ID}`,
    );

    const isAgencyMode =
      postProcessProviderId === AGENCY_POST_PROCESS_PROVIDER_ID ||
      ttsProviderMode === "external";

    const handleChange = async (agencyEnabled: boolean) => {
      const providerId = agencyEnabled
        ? AGENCY_POST_PROCESS_PROVIDER_ID
        : LOCAL_POST_PROCESS_PROVIDER_ID;
      const ttsMode: TtsProviderMode = agencyEnabled ? "external" : "internal";

      setIsApplying(true);
      try {
        await setPostProcessProvider(providerId);
        await updateTtsProviderSettings({ mode: ttsMode });
        await refreshSettings();
      } catch (error) {
        console.error("Failed to update processing mode:", error);
      } finally {
        setIsApplying(false);
      }
    };

    const handleAgencyApiKeyChange = (value: string) => {
      const trimmed = value.trim();
      if (trimmed !== agencyApiKey) {
        void updatePostProcessApiKey(AGENCY_POST_PROCESS_PROVIDER_ID, trimmed);
      }
    };

    return (
      <>
        <ToggleSwitch
          checked={isAgencyMode}
          onChange={handleChange}
          isUpdating={isApplying}
          label={t("settings.general.aiProcessingLocation.label")}
          description={t("settings.general.aiProcessingLocation.description")}
          descriptionMode={descriptionMode}
          grouped={grouped}
        />
        {isAgencyMode ? (
          <SettingContainer
            title={t("settings.postProcessing.api.apiKey.title")}
            description={t("settings.postProcessing.api.apiKey.description")}
            descriptionMode={descriptionMode}
            layout="horizontal"
            grouped={grouped}
          >
            <div className="flex items-center gap-2">
              <ApiKeyField
                value={agencyApiKey}
                onBlur={handleAgencyApiKeyChange}
                placeholder={t(
                  "settings.postProcessing.api.apiKey.placeholder",
                )}
                disabled={isAgencyApiKeyUpdating || isApplying}
                className="min-w-[320px]"
              />
            </div>
          </SettingContainer>
        ) : null}
      </>
    );
  });
