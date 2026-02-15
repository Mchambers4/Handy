import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Loader2 } from "lucide-react";
import { useModelBootProvisioning } from "@/hooks/useModelBootProvisioning";
import { useSettings } from "@/hooks/useSettings";
import { commands } from "@/bindings";
import { Button } from "@/components/ui/Button";
import { SettingsGroup } from "@/components/ui/SettingsGroup";
import { UserIdentitySettings } from "@/components/settings/UserIdentitySettings";
import ProvisioningProgress from "./ProvisioningProgress";

interface BootGateProps {
  onComplete: () => void;
  onBack?: () => void;
}

const BootGate: React.FC<BootGateProps> = ({ onComplete, onBack }) => {
  const { t } = useTranslation();
  const [showDetails, setShowDetails] = useState(false);
  const [retrying, setRetrying] = useState(false);
  const [logPath, setLogPath] = useState<string | null>(null);
  const { settings } = useSettings();
  const { loading, error, bootStatus, provisioningState, isReady, retry } =
    useModelBootProvisioning(true);

  const categories = useMemo(
    () => provisioningState?.categories ?? bootStatus?.categories ?? [],
    [bootStatus?.categories, provisioningState?.categories],
  );

  const hasFailedCategory = categories.some((category) => category.status === "failed");
  const hasDownloadingCategory = categories.some(
    (category) => category.status === "downloading",
  );
  const hasRequiredIdentity = [
    settings?.username,
    settings?.rank,
    settings?.agency,
    settings?.jurisdiction,
  ].every((value) => typeof value === "string" && value.trim().length > 0);
  const canAdvance =
    isReady && !loading && !retrying && !hasDownloadingCategory && hasRequiredIdentity;
  const detailText =
    categories.find((category) => category.errorMessage)?.errorMessage ?? error;

  useEffect(() => {
    if (!showDetails) {
      return;
    }

    commands.getAppDirPath().then((result) => {
      if (result.status === "ok") {
        setLogPath(`${result.data}\\models\\installed.json`);
      }
    });
  }, [showDetails]);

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

        {loading && categories.length === 0 ? (
          <div className="w-full py-6 flex items-center justify-center">
            <Loader2 className="w-6 h-6 animate-spin text-text/50" />
          </div>
        ) : (
          <ProvisioningProgress categories={categories} />
        )}

        <SettingsGroup title={t("bootProvisioning.confirmIdentityTitle")}>
          <p className="text-sm text-text/70 px-3 pt-1 pb-2">
            {t("bootProvisioning.confirmIdentityDescription")}
          </p>
          <UserIdentitySettings tooltipInTabOrder={false} />
        </SettingsGroup>

        {hasFailedCategory && (
          <div className="flex items-center gap-3">
            <button
              type="button"
              onClick={async () => {
                setRetrying(true);
                try {
                  await retry();
                } finally {
                  setRetrying(false);
                }
              }}
              disabled={retrying || loading}
              className="px-3 py-2 rounded bg-logo-primary text-white text-sm disabled:opacity-50"
            >
              {retrying ? t("common.loading") : t("bootProvisioning.retry")}
            </button>

            <button
              type="button"
              onClick={() => setShowDetails((previous) => !previous)}
              className="px-3 py-2 rounded border border-mid-gray/30 text-sm text-text"
            >
              {showDetails
                ? t("bootProvisioning.hideDetails")
                : t("bootProvisioning.viewDetails")}
            </button>
          </div>
        )}

        {showDetails && detailText && (
          <div className="p-3 rounded border border-mid-gray/30 bg-white/5">
            <p className="text-sm text-text/70 mb-1">
              {t("bootProvisioning.detailsLabel")}
            </p>
            <p className="text-sm text-text">{detailText}</p>
            {logPath && (
              <>
                <p className="text-sm text-text/70 mt-2 mb-1">
                  {t("bootProvisioning.logPathLabel")}
                </p>
                <p className="text-sm text-text break-all">{logPath}</p>
              </>
            )}
          </div>
        )}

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
