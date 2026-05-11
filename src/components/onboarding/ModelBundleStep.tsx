import type { FC } from "react";
import { useTranslation } from "react-i18next";
import type {
  ModelBundleErrorEvent,
  ModelBundlePhase,
  ModelBundleProgressEvent,
} from "@/lib/types";
import { Button } from "@/components/ui/Button";

interface ModelBundleStepProps {
  phase: ModelBundlePhase;
  progress: ModelBundleProgressEvent | null;
  error: ModelBundleErrorEvent | null;
  correlationId?: string | null;
  stalledForMs?: number | null;
  canRetry?: boolean;
  canRedownload?: boolean;
  showBackToKey?: boolean;
  onRetry: () => Promise<void>;
  onRedownload: () => Promise<void>;
  onBackToKey?: () => void;
}

const statusKeyForPhase = (phase: ModelBundlePhase): string => {
  if (phase === "idle") return "idle";
  if (phase === "requesting_url") return "requestingUrl";
  if (phase === "extracting") return "extracting";
  if (phase === "validating") return "validating";
  if (phase === "success") return "ready";
  return "downloading";
};

const phaseErrorKey = (phase: ModelBundleErrorEvent["phase"]) => {
  if (phase === "requesting_url") return "requestingUrl";
  if (phase === "downloading") return "downloading";
  if (phase === "extracting") return "extracting";
  if (phase === "validating") return "validating";
  return "cleanup";
};

const percentText = (
  progress: ModelBundleProgressEvent | null,
): string | null => {
  if (typeof progress?.percent !== "number") {
    return null;
  }
  return `${Math.max(0, Math.min(100, Math.round(progress.percent)))}%`;
};

const resolveProgressPercent = (
  progress: ModelBundleProgressEvent | null,
): number | null => {
  if (typeof progress?.percent === "number") {
    return Math.max(0, Math.min(100, Math.round(progress.percent)));
  }

  if (
    typeof progress?.extractedCount === "number" &&
    typeof progress?.totalCount === "number" &&
    progress.totalCount > 0
  ) {
    return Math.max(
      0,
      Math.min(
        100,
        Math.round((progress.extractedCount / progress.totalCount) * 100),
      ),
    );
  }

  return null;
};

const ModelBundleStep: FC<ModelBundleStepProps> = ({
  phase,
  progress,
  error,
  correlationId = null,
  stalledForMs = null,
  canRetry = true,
  canRedownload = true,
  showBackToKey = false,
  onRetry,
  onRedownload,
  onBackToKey,
}) => {
  const { t } = useTranslation();
  const isPreparing = phase === "extracting" || phase === "validating";
  const progressPercentValue = resolveProgressPercent(progress);
  const progressPercent =
    progressPercentValue !== null
      ? `${progressPercentValue}%`
      : percentText(progress);

  const statusText = (() => {
    if (phase === "downloading") {
      if (progressPercent) {
        return t("onboarding.modelBundle.status.downloadingPercent", {
          percent: progressPercent,
        });
      }
      return t("onboarding.modelBundle.status.downloading");
    }

    if (phase === "extracting") {
      if (
        typeof progress?.extractedCount === "number" &&
        typeof progress?.totalCount === "number"
      ) {
        return t("onboarding.modelBundle.status.extractingFiles", {
          extracted: progress.extractedCount,
          total: progress.totalCount,
        });
      }
      return t("onboarding.modelBundle.status.extracting");
    }

    return t(`onboarding.modelBundle.status.${statusKeyForPhase(phase)}`);
  })();

  return (
    <div className="w-full rounded border border-mid-gray/20 p-4 bg-white/5">
      <h3 className="text-lg font-medium text-text">
        {isPreparing
          ? t("onboarding.modelBundle.prepareTitle")
          : t("onboarding.modelBundle.downloadTitle")}
      </h3>

      <p className="mt-2 text-sm text-text/70">{statusText}</p>

      {progressPercentValue !== null ? (
        <div className="mt-2">
          <div className="h-2 w-full overflow-hidden rounded bg-mid-gray/20">
            <div
              className="h-full bg-text/70 transition-[width] duration-300"
              style={{ width: `${progressPercentValue}%` }}
            />
          </div>
        </div>
      ) : null}

      {error ? (
        <div className="mt-3 rounded border border-red-500/20 bg-red-500/10 p-3">
          <p className="text-sm text-red-300">
            {t(`onboarding.modelBundle.errors.${phaseErrorKey(error.phase)}`)}
          </p>
          <p className="mt-1 text-xs text-red-300/80">{error.message}</p>

          <div className="mt-3 flex flex-wrap gap-2">
            {canRetry ? (
              <Button
                size="sm"
                variant="primary"
                onClick={() => void onRetry()}
              >
                {t("onboarding.modelBundle.retry")}
              </Button>
            ) : null}
            {canRedownload ? (
              <Button
                size="sm"
                variant="secondary"
                onClick={() => void onRedownload()}
              >
                {t("onboarding.modelBundle.redownload")}
              </Button>
            ) : null}
            {showBackToKey && onBackToKey ? (
              <Button size="sm" variant="ghost" onClick={onBackToKey}>
                {t("onboarding.modelBundle.backToKey")}
              </Button>
            ) : null}
          </div>
        </div>
      ) : null}
    </div>
  );
};

export default ModelBundleStep;
