import { useTranslation } from "react-i18next";
import type { ProvisioningCategoryState } from "@/lib/types";
import type { ModelCategory } from "@/lib/types";

interface ProvisioningProgressProps {
  categories: ProvisioningCategoryState[];
}

const ProvisioningProgress: React.FC<ProvisioningProgressProps> = ({
  categories,
}) => {
  const { t } = useTranslation();
  const orderedCategories: ModelCategory[] = ["stt", "tts", "llm"];
  const categoryById = new Map(
    categories.map((category) => [category.category, category]),
  );
  const activeStepId =
    orderedCategories.find((categoryId) => {
      const category = categoryById.get(categoryId);
      return category?.status !== "ready";
    }) ?? null;
  const allReady = orderedCategories.every(
    (categoryId) => categoryById.get(categoryId)?.status === "ready",
  );

  return (
    <div className="w-full p-3 rounded-lg bg-white/5 border border-mid-gray/20 space-y-3">
      {orderedCategories.map((categoryId, index) => {
        const category = categoryById.get(categoryId);
        const status = category?.status ?? "queued";
        const rawPercent =
          status === "ready"
            ? 100
            : Math.min(100, Math.max(0, category?.progressPercent ?? 0));
        const percent = Math.round(rawPercent);
        const stepLabel = `${t(`bootProvisioning.categories.${categoryId}`)} ${index + 1}/${orderedCategories.length}`;
        const isReady = status === "ready";
        const isActiveDownloading =
          activeStepId === categoryId && status === "downloading";

        return (
          <div key={categoryId} className="space-y-1">
            {isReady ? (
              <p className="text-sm text-text/90">
                {`✔ ${t(`bootProvisioning.categories.${categoryId}`)}: ${t("bootProvisioning.status.ready")}`}
              </p>
            ) : (
              <>
                <p className="text-sm font-medium text-text">{stepLabel}</p>
                <p className="text-sm text-text/70">
                  {status === "downloading"
                    ? t("bootProvisioning.status.downloadingWithPercent", {
                        percent,
                      })
                    : t(`bootProvisioning.status.${status}`)}
                </p>
                {isActiveDownloading ? (
                  <div className="mt-1 h-2 w-full rounded bg-white/10 overflow-hidden">
                    <div
                      className="h-full bg-logo-primary transition-all"
                      style={{ width: `${rawPercent}%` }}
                    />
                  </div>
                ) : null}
              </>
            )}
          </div>
        );
      })}

      {allReady ? (
        <p className="text-sm font-medium text-text/90 pt-1">
          {`✔ ${t("bootProvisioning.allSystemsReady")}`}
        </p>
      ) : null}
    </div>
  );
};

export default ProvisioningProgress;
