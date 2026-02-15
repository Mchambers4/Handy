import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Eye, EyeOff } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { useSettings } from "@/hooks/useSettings";

interface PartnerKeyOnboardingProps {
  onComplete: (apiKey: string) => void;
}

const MIN_KEY_LENGTH = 8;

const isValidPartnerKey = (value: string): boolean => {
  const trimmed = value.trim();
  if (trimmed.length < MIN_KEY_LENGTH) {
    return false;
  }

  return !/\s/.test(trimmed);
};

const PartnerKeyOnboarding: React.FC<PartnerKeyOnboardingProps> = ({
  onComplete,
}) => {
  const { t } = useTranslation();
  const { setTtsProviderApiKey } = useSettings();
  const [partnerKey, setPartnerKey] = useState("");
  const [showKey, setShowKey] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [isSaving, setIsSaving] = useState(false);

  const trimmedKey = useMemo(() => partnerKey.trim(), [partnerKey]);

  const validate = (): boolean => {
    if (!trimmedKey) {
      setError(t("onboarding.partnerKey.errors.required"));
      return false;
    }

    if (!isValidPartnerKey(trimmedKey)) {
      setError(t("onboarding.partnerKey.errors.invalidFormat"));
      return false;
    }

    setError(null);
    return true;
  };

  const handleContinue = async () => {
    if (!validate()) {
      return;
    }

    try {
      setIsSaving(true);
      await setTtsProviderApiKey(trimmedKey);
      onComplete(trimmedKey);
    } catch (saveError) {
      setError(
        saveError instanceof Error
          ? saveError.message
          : t("onboarding.partnerKey.errors.saveFailed"),
      );
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <div className="h-screen w-screen flex flex-col items-center justify-center p-6 gap-6">
      <div className="max-w-xl w-full flex flex-col gap-4">
        <div className="text-center">
          <h2 className="text-2xl font-semibold text-text">
            {t("onboarding.partnerKey.title")}
          </h2>
          <p className="mt-2 text-text/70">{t("onboarding.partnerKey.description")}</p>
        </div>

        <div className="flex flex-col gap-2">
          <label className="text-sm font-medium text-text" htmlFor="partner-key-input">
            {t("onboarding.partnerKey.inputLabel")}
          </label>
          <div className="flex items-center gap-2">
            <Input
              id="partner-key-input"
              type={showKey ? "text" : "password"}
              value={partnerKey}
              onChange={(event) => {
                setPartnerKey(event.target.value);
                if (error) {
                  setError(null);
                }
              }}
              placeholder={t("onboarding.partnerKey.placeholder")}
              autoFocus
              className="flex-1"
            />
            <Button
              type="button"
              variant="ghost"
              size="md"
              onClick={() => setShowKey((previous) => !previous)}
              aria-label={
                showKey
                  ? t("onboarding.partnerKey.hide")
                  : t("onboarding.partnerKey.show")
              }
            >
              {showKey ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
            </Button>
          </div>
          {error ? <p className="text-xs text-red-400">{error}</p> : null}
        </div>

        <div className="flex justify-end">
          <Button
            type="button"
            size="md"
            variant="primary"
            onClick={handleContinue}
            disabled={isSaving}
          >
            {isSaving ? t("common.loading") : t("onboarding.partnerKey.continue")}
          </Button>
        </div>
      </div>
    </div>
  );
};

export default PartnerKeyOnboarding;
