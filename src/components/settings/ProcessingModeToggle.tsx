import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useSettings } from "../../hooks/useSettings";
import type { TtsProviderMode } from "@/lib/types";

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
      setPostProcessProvider,
      updateTtsProviderSettings,
      refreshSettings,
    } = useSettings();
    const [isApplying, setIsApplying] = useState(false);

    const postProcessProviderId = getSetting("post_process_provider_id");
    const ttsProviderMode =
      (getSetting("tts_provider_mode") as TtsProviderMode | undefined)
      ?? "internal";

    const isAgencyMode =
      postProcessProviderId === AGENCY_POST_PROCESS_PROVIDER_ID
      || ttsProviderMode === "external";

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

    return (
      <ToggleSwitch
        checked={isAgencyMode}
        onChange={handleChange}
        isUpdating={isApplying}
        label={t("settings.general.aiProcessingLocation.label")}
        description={t("settings.general.aiProcessingLocation.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  });
