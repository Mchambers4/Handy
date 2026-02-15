import { useCallback, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useSettings } from "@/hooks/useSettings";
import { Button } from "@/components/ui/Button";
import { SettingsGroup } from "@/components/ui/SettingsGroup";
import { UserIdentitySettings } from "@/components/settings/UserIdentitySettings";
import type { InstallModelBundleResponse } from "@/lib/types";
import OnboardingFlow from "./OnboardingFlow";

interface BootGateProps {
  onComplete: () => void;
  onBack?: () => void;
  apiKey: string | null;
}

const BootGate: React.FC<BootGateProps> = ({ onComplete, onBack, apiKey }) => {
  const { t } = useTranslation();
  const [bundleInstalled, setBundleInstalled] = useState(false);
  const [bundleResponse, setBundleResponse] = useState<InstallModelBundleResponse | null>(null);
  const { settings } = useSettings();

  const hasRequiredIdentity = [
    settings?.username,
    settings?.rank,
    settings?.agency,
    settings?.jurisdiction,
  ].every((value) => typeof value === "string" && value.trim().length > 0);
  const canAdvance = bundleInstalled && hasRequiredIdentity;

  const handleBundleSuccess = useCallback((response: InstallModelBundleResponse) => {
    setBundleInstalled(true);
    setBundleResponse(response);
  }, []);

  return (
    <div className="h-screen w-screen flex flex-col items-center justify-center p-6 gap-6">
      <div className="max-w-xl w-full flex flex-col gap-4">
        <div className="text-center">
          <h2 className="text-2xl font-semibold text-text">
            {t("bootProvisioning.title")}
          </h2>
          <p className="mt-2 text-text/70">{t("bootProvisioning.subtitle")}</p>
          <p className="mt-1 text-text/70">{t("bootProvisioning.preparingTools")}</p>
        </div>

        <OnboardingFlow
          enabled={!bundleInstalled}
          apiKey={apiKey}
          onBackToKey={onBack}
          onSuccess={handleBundleSuccess}
        />

        {bundleResponse ? (
          <p className="text-xs text-text/60">
            {bundleResponse.version}
          </p>
        ) : null}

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
          <Button
            size="md"
            variant="primary"
            onClick={onComplete}
            disabled={!canAdvance}
          >
            {t("bootProvisioning.continue")}
          </Button>
        </div>
      </div>
    </div>
  );
};

export default BootGate;
