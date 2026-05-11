import { useTranslation } from "react-i18next";
import type { ProvisioningCategoryState } from "@/lib/types";

interface ProvisioningStatusRowProps {
  categoryState: ProvisioningCategoryState;
}

const ProvisioningStatusRow: React.FC<ProvisioningStatusRowProps> = ({
  categoryState,
}) => {
  const { t } = useTranslation();
  const progress = categoryState.progressPercent ?? 0;

  return (
    <div className="w-full p-3 rounded-lg bg-white/5 border border-mid-gray/20">
      <div className="flex items-center justify-between gap-3">
        <span className="text-sm font-medium text-text">
          {t(`bootProvisioning.categories.${categoryState.category}`)}
        </span>
        <span className="text-xs text-text/70">
          {t(`bootProvisioning.status.${categoryState.status}`)}
        </span>
      </div>
      <div className="mt-2 h-1.5 w-full rounded bg-white/10 overflow-hidden">
        <div
          className="h-full bg-logo-primary transition-all"
          style={{ width: `${Math.min(100, Math.max(0, progress))}%` }}
        />
      </div>
    </div>
  );
};

export default ProvisioningStatusRow;
