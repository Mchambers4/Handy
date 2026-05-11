import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { SettingContainer } from "../../ui/SettingContainer";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { useSettings } from "../../../hooks/useSettings";

interface ExternalTtsSettingsFormProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

interface ValidationErrors {
  endpoint?: string;
}

const isValidUrl = (candidate: string): boolean => {
  try {
    new URL(candidate);
    return true;
  } catch {
    return false;
  }
};

export const ExternalTtsSettingsForm: React.FC<
  ExternalTtsSettingsFormProps
> = ({ descriptionMode = "tooltip", grouped = false }) => {
  const { t } = useTranslation();
  const {
    getTtsProviderSettings,
    setTtsProviderApiKey,
    updateTtsProviderSettings,
  } = useSettings();

  const [endpoint, setEndpoint] = useState("");
  const [tokenApiKey, setTokenApiKey] = useState("");
  const [tokenApiKeyMasked, setTokenApiKeyMasked] = useState<string | null>(
    null,
  );
  const [errors, setErrors] = useState<ValidationErrors>({});
  const [isSaving, setIsSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;

    getTtsProviderSettings()
      .then((providerSettings) => {
        if (cancelled) {
          return;
        }

        setEndpoint(providerSettings.external?.endpoint ?? "");
        setTokenApiKeyMasked(
          providerSettings.external?.tokenApiKeyMasked ?? null,
        );
      })
      .catch((error) => {
        console.error("Failed to load external TTS settings:", error);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  const validate = (): boolean => {
    const nextErrors: ValidationErrors = {};

    if (!endpoint.trim()) {
      nextErrors.endpoint = t("settings.debug.ttsProvider.errors.required");
    } else if (!isValidUrl(endpoint.trim())) {
      nextErrors.endpoint = t("settings.debug.ttsProvider.errors.invalidUrl");
    }

    setErrors(nextErrors);
    return Object.keys(nextErrors).length === 0;
  };

  const handleSave = async () => {
    if (!validate()) {
      return;
    }

    const submittedApiKey = tokenApiKey.trim();

    try {
      setIsSaving(true);
      setSaveError(null);

      let maskedFromKeySave: string | null = null;
      if (submittedApiKey) {
        maskedFromKeySave = await setTtsProviderApiKey(submittedApiKey);
      }

      const response = await updateTtsProviderSettings({
        endpoint: endpoint.trim(),
      });

      const maskedValue =
        maskedFromKeySave ?? response.external?.tokenApiKeyMasked ?? null;
      if (submittedApiKey && !maskedValue) {
        setSaveError(
          "Token API key could not be verified in settings storage. Please try again.",
        );
        return;
      }

      setTokenApiKey("");
      setTokenApiKeyMasked(maskedValue);
    } catch (error) {
      console.error("Failed to save external TTS settings:", error);
      setSaveError(error instanceof Error ? error.message : String(error));
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <div data-testid="external-tts-settings-form">
      <SettingContainer
        title={t("settings.debug.ttsProvider.ttsEndpoint.title")}
        description={t("settings.debug.ttsProvider.ttsEndpoint.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      >
        <Input
          data-testid="tts-endpoint-input"
          className="min-w-[320px]"
          variant="compact"
          type="url"
          value={endpoint}
          placeholder={t("settings.debug.ttsProvider.ttsEndpoint.placeholder")}
          onChange={(event) => setEndpoint(event.target.value)}
        />
        {errors.endpoint ? (
          <p className="mt-2 text-xs text-red-400">{errors.endpoint}</p>
        ) : null}
      </SettingContainer>

      <SettingContainer
        title={t("settings.debug.ttsProvider.tokenApiKey.title")}
        description={t("settings.debug.ttsProvider.tokenApiKey.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      >
        <Input
          data-testid="tts-token-api-key-input"
          className="min-w-[320px]"
          variant="compact"
          type="password"
          value={tokenApiKey}
          placeholder={
            tokenApiKeyMasked ??
            t("settings.debug.ttsProvider.tokenApiKey.placeholder")
          }
          onChange={(event) => setTokenApiKey(event.target.value)}
        />
      </SettingContainer>

      <div className="flex justify-end pt-2">
        <Button
          data-testid="external-tts-save-button"
          size="sm"
          variant="secondary"
          onClick={handleSave}
          disabled={isSaving}
        >
          {t("common.save")}
        </Button>
      </div>
      {saveError ? (
        <p
          className="pt-2 text-xs text-red-400"
          data-testid="external-tts-save-error"
        >
          {saveError}
        </p>
      ) : null}
    </div>
  );
};
