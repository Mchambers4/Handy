import { useEffect, type FC } from "react";
import type { InstallModelBundleResponse } from "@/lib/types";
import { useModelBundleInstall } from "@/hooks/useModelBundleInstall";
import ModelBundleStep from "./ModelBundleStep";

interface OnboardingFlowProps {
  apiKey: string | null;
  enabled: boolean;
  onBackToKey?: () => void;
  onSuccess: (response: InstallModelBundleResponse) => void;
}

const OnboardingFlow: FC<OnboardingFlowProps> = ({
  apiKey,
  enabled,
  onBackToKey,
  onSuccess,
}) => {
  const state = useModelBundleInstall({ enabled, apiKey });

  useEffect(() => {
    if (!state.response) {
      return;
    }
    onSuccess(state.response);
  }, [onSuccess, state.response]);

  return (
    <ModelBundleStep
      phase={state.phase}
      progress={state.progress}
      error={state.error}
      correlationId={state.correlationId}
      stalledForMs={state.stalledForMs}
      canRetry={state.canRetry}
      canRedownload={state.canRedownload}
      showBackToKey={state.shouldReturnToKey}
      onRetry={state.retry}
      onRedownload={state.redownload}
      onBackToKey={onBackToKey}
    />
  );
};

export default OnboardingFlow;
