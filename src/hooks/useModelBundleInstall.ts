import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { commands } from "@/bindings";
import type {
  InstallModelBundleResponse,
  ModelBundleErrorEvent,
  ModelBundlePhase,
  ModelBundleProgressEvent,
} from "@/lib/types";
import { useOnboardingStore } from "@/stores/onboardingStore";

interface UseModelBundleInstallOptions {
  enabled: boolean;
  apiKey: string | null;
}

interface UseModelBundleInstallState {
  phase: ModelBundlePhase;
  progress: ModelBundleProgressEvent | null;
  error: ModelBundleErrorEvent | null;
  response: InstallModelBundleResponse | null;
  canRetry: boolean;
  canRedownload: boolean;
  shouldReturnToKey: boolean;
  retry: () => Promise<void>;
  redownload: () => Promise<void>;
}

const DEFAULT_VERSION_HINT = "latest";

const toPhaseFromProgress = (phase: "download" | "extract"): ModelBundlePhase => {
  if (phase === "download") {
    return "downloading";
  }
  return "extracting";
};

const normalizeError = (error: unknown): ModelBundleErrorEvent => ({
  phase: "downloading",
  errorCode: "model_bundle_install_failed",
  message: error instanceof Error ? error.message : String(error),
  retryable: true,
});

const toStoreRetryPhase = (
  phase: ModelBundlePhase | ModelBundleErrorEvent["phase"],
): "downloading" | "extracting" | "validating" | null => {
  if (phase === "downloading") return "downloading";
  if (phase === "extracting") return "extracting";
  if (phase === "validating") return "validating";
  return null;
};

export const useModelBundleInstall = (
  options: UseModelBundleInstallOptions,
): UseModelBundleInstallState => {
  const { enabled, apiKey } = options;
  const [phase, setPhase] = useState<ModelBundlePhase>("idle");
  const [progress, setProgress] = useState<ModelBundleProgressEvent | null>(null);
  const [error, setError] = useState<ModelBundleErrorEvent | null>(null);
  const [response, setResponse] = useState<InstallModelBundleResponse | null>(null);
  const {
    canRetryPhase,
    incrementRetry,
    resetForRedownload,
    setCorrelationId,
    setError: setStoreError,
    setPhase: setStorePhase,
  } = useOnboardingStore();
  const runCounter = useRef(0);
  const activeCorrelationId = useRef<string | null>(null);

  const runInstall = useCallback(async () => {
    if (!enabled || !apiKey?.trim()) {
      return;
    }

    runCounter.current += 1;
    const currentRun = runCounter.current;

    setError(null);
    setStoreError(null);
    setCorrelationId(null);
    activeCorrelationId.current = null;
    setProgress(null);
    setResponse(null);
    setPhase("requesting_url");
    setStorePhase("requesting_url");

    try {
      const result = await commands.installModelBundle({
        apiKey,
        version: DEFAULT_VERSION_HINT,
        packageFilename: null,
      });

      if (currentRun !== runCounter.current) {
        return;
      }

      if (result.status === "error") {
        throw new Error(result.error);
      }

      setResponse(result.data);
      setCorrelationId(result.data.correlationId);
      activeCorrelationId.current = result.data.correlationId;
      setPhase("success");
      setStorePhase("success");
    } catch (installError) {
      if (currentRun !== runCounter.current) {
        return;
      }
      const normalized = normalizeError(installError);
      setError(normalized);
      setStoreError(normalized);
      setPhase("error");
      setStorePhase("error");
    }
  }, [apiKey, enabled, setCorrelationId, setStoreError, setStorePhase]);

  const retry = useCallback(async () => {
    const retryPhase = toStoreRetryPhase(error?.phase ?? phase);
    if (!retryPhase || !canRetryPhase(retryPhase)) {
      return;
    }

    incrementRetry(retryPhase);
    await runInstall();
  }, [canRetryPhase, error?.phase, incrementRetry, phase, runInstall]);

  const redownload = useCallback(async () => {
    resetForRedownload();
    await runInstall();
  }, [resetForRedownload, runInstall]);

  useEffect(() => {
    if (!enabled || !apiKey?.trim()) {
      return;
    }

    runInstall().catch(() => undefined);
  }, [apiKey, enabled, runInstall]);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    const progressPromise = listen<ModelBundleProgressEvent>(
      "download-progress",
      (event) => {
        const payloadCorrelationId = (event.payload as { correlationId?: string }).correlationId;
        if (payloadCorrelationId && activeCorrelationId.current && payloadCorrelationId !== activeCorrelationId.current) {
          return;
        }
        if (payloadCorrelationId && !activeCorrelationId.current) {
          activeCorrelationId.current = payloadCorrelationId;
          setCorrelationId(payloadCorrelationId);
        }

        setProgress(event.payload);
        setPhase(toPhaseFromProgress(event.payload.phase));
        setStorePhase(toPhaseFromProgress(event.payload.phase));
      },
    );

    const errorPromise = listen<ModelBundleErrorEvent>("model-bundle-error", (event) => {
      if (
        event.payload.correlationId &&
        activeCorrelationId.current &&
        event.payload.correlationId !== activeCorrelationId.current
      ) {
        return;
      }
      if (event.payload.correlationId && !activeCorrelationId.current) {
        activeCorrelationId.current = event.payload.correlationId;
        setCorrelationId(event.payload.correlationId);
      }

      setError(event.payload);
      setStoreError(event.payload);
      setPhase("error");
      setStorePhase("error");
    });

    return () => {
      progressPromise.then((unlisten) => unlisten());
      errorPromise.then((unlisten) => unlisten());
    };
  }, [enabled, setCorrelationId, setStoreError, setStorePhase]);

  const retryPhase = toStoreRetryPhase(error?.phase ?? phase);
  const canRetry =
    !!retryPhase &&
    (error?.retryable ?? true) &&
    canRetryPhase(retryPhase);
  const canRedownload = phase === "error";
  const shouldReturnToKey =
    phase === "error" &&
    (error?.phase === "requesting_url" || error?.errorCode === "auth_invalid_key");

  return useMemo(
    () => ({
      phase,
      progress,
      error,
      response,
      canRetry,
      canRedownload,
      shouldReturnToKey,
      retry,
      redownload,
    }),
    [canRedownload, canRetry, error, phase, progress, redownload, response, retry, shouldReturnToKey],
  );
};
