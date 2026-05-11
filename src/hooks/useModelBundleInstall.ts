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
  correlationId: string | null;
  stalledForMs: number | null;
  canRetry: boolean;
  canRedownload: boolean;
  shouldReturnToKey: boolean;
  retry: () => Promise<void>;
  redownload: () => Promise<void>;
}

const DEFAULT_VERSION_HINT = "v1";
const MODEL_BUNDLE_LOG_PREFIX = "[onboarding:model-bundle]";
const STALL_WARN_AFTER_MS = 15_000;
const STALL_CHECK_INTERVAL_MS = 10_000;
const ACTIVE_INSTALL_PHASES: ModelBundlePhase[] = [
  "requesting_url",
  "downloading",
  "extracting",
  "validating",
];

const toPhaseFromProgress = (
  phase: "download" | "extract",
): ModelBundlePhase => {
  if (phase === "download") {
    return "downloading";
  }
  return "extracting";
};

const toNumber = (value: unknown): number | undefined => {
  if (typeof value === "number" && Number.isFinite(value)) {
    return value;
  }
  return undefined;
};

const toString = (value: unknown): string | undefined => {
  return typeof value === "string" ? value : undefined;
};

const normalizeProgressEvent = (
  payload: unknown,
): ModelBundleProgressEvent & { correlationId?: string } => {
  const record = (payload ?? {}) as Record<string, unknown>;

  const phaseValue = record.phase;
  const normalizedPhase = phaseValue === "extract" ? "extract" : "download";

  return {
    correlationId:
      toString(record.correlationId) ?? toString(record.correlation_id),
    phase: normalizedPhase,
    downloadedBytes:
      toNumber(record.downloadedBytes) ?? toNumber(record.downloaded_bytes),
    totalBytes: toNumber(record.totalBytes) ?? toNumber(record.total_bytes),
    percent: toNumber(record.percent),
    speedBps: toNumber(record.speedBps) ?? toNumber(record.speed_bps),
    etaSeconds: toNumber(record.etaSeconds) ?? toNumber(record.eta_seconds),
    currentFile: toString(record.currentFile) ?? toString(record.current_file),
    extractedCount:
      toNumber(record.extractedCount) ?? toNumber(record.extracted_count),
    totalCount: toNumber(record.totalCount) ?? toNumber(record.total_count),
  };
};

const normalizeErrorEvent = (payload: unknown): ModelBundleErrorEvent => {
  const record = (payload ?? {}) as Record<string, unknown>;

  const phase = toString(record.phase);
  const normalizedPhase: ModelBundleErrorEvent["phase"] =
    phase === "requesting_url" ||
    phase === "downloading" ||
    phase === "extracting" ||
    phase === "validating" ||
    phase === "cleanup"
      ? phase
      : "downloading";

  return {
    phase: normalizedPhase,
    errorCode:
      toString(record.errorCode) ??
      toString(record.error_code) ??
      "model_bundle_install_failed",
    message: toString(record.message) ?? "Model bundle install failed",
    retryable:
      typeof record.retryable === "boolean" ? record.retryable : undefined,
    correlationId:
      toString(record.correlationId) ?? toString(record.correlation_id),
    details:
      record.details && typeof record.details === "object"
        ? (record.details as Record<string, unknown>)
        : undefined,
  };
};

const normalizeError = (error: unknown): ModelBundleErrorEvent => ({
  phase: "downloading",
  errorCode: "model_bundle_install_failed",
  message: error instanceof Error ? error.message : String(error),
  retryable: true,
});

interface ModelBundleStartedEvent {
  correlationId?: string;
  correlation_id?: string;
  phase?: string;
}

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
  const [progress, setProgress] = useState<ModelBundleProgressEvent | null>(
    null,
  );
  const [error, setError] = useState<ModelBundleErrorEvent | null>(null);
  const [response, setResponse] = useState<InstallModelBundleResponse | null>(
    null,
  );
  const [correlationId, setUiCorrelationId] = useState<string | null>(null);
  const [stalledForMs, setStalledForMs] = useState<number | null>(null);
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
  const phaseRef = useRef<ModelBundlePhase>("idle");
  const lastLoggedPhase = useRef<ModelBundlePhase | null>(null);
  const lastDownloadPercentBucket = useRef<number>(-1);
  const lastExtractedCountLogged = useRef<number>(0);
  const lastProgressAtMs = useRef<number>(0);

  const logContext = useCallback(
    (extra?: Record<string, unknown>) => ({
      run: runCounter.current,
      phase: phaseRef.current,
      correlationId: activeCorrelationId.current,
      ...extra,
    }),
    [],
  );

  const logInfo = useCallback(
    (message: string, extra?: Record<string, unknown>) => {
      console.info(`${MODEL_BUNDLE_LOG_PREFIX} ${message}`, logContext(extra));
    },
    [logContext],
  );

  const logWarn = useCallback(
    (message: string, extra?: Record<string, unknown>) => {
      console.warn(`${MODEL_BUNDLE_LOG_PREFIX} ${message}`, logContext(extra));
    },
    [logContext],
  );

  const logDebug = useCallback(
    (message: string, extra?: Record<string, unknown>) => {
      console.debug(`${MODEL_BUNDLE_LOG_PREFIX} ${message}`, logContext(extra));
    },
    [logContext],
  );

  const logError = useCallback(
    (message: string, extra?: Record<string, unknown>) => {
      console.error(`${MODEL_BUNDLE_LOG_PREFIX} ${message}`, logContext(extra));
    },
    [logContext],
  );

  useEffect(() => {
    phaseRef.current = phase;
  }, [phase]);

  const runInstall = useCallback(
    async (force = false) => {
      if (!enabled) {
        logInfo("install skipped", {
          enabled,
          hasApiKey: Boolean(apiKey?.trim()),
        });
        return;
      }

      if (!force) {
        const activeStorePhase = useOnboardingStore.getState().phase;
        if (ACTIVE_INSTALL_PHASES.includes(activeStorePhase)) {
          logWarn("install skipped because another attempt is active", {
            activeStorePhase,
          });
          return;
        }
      }

      const resolvedApiKey = apiKey?.trim() ?? "";

      runCounter.current += 1;
      const currentRun = runCounter.current;
      lastProgressAtMs.current = Date.now();
      lastLoggedPhase.current = null;
      lastDownloadPercentBucket.current = -1;
      lastExtractedCountLogged.current = 0;

      logInfo("install started", {
        hasApiKey: resolvedApiKey.length > 0,
        apiKeyLength: resolvedApiKey.length,
        versionHint: DEFAULT_VERSION_HINT,
      });

      setError(null);
      setStoreError(null);
      setCorrelationId(null);
      setUiCorrelationId(null);
      activeCorrelationId.current = null;
      setProgress(null);
      setStalledForMs(null);
      setResponse(null);
      setPhase("requesting_url");
      setStorePhase("requesting_url");

      try {
        logInfo("invoking installModelBundle command", {
          versionHint: DEFAULT_VERSION_HINT,
        });
        const result = await commands.installModelBundle({
          apiKey: resolvedApiKey,
          version: DEFAULT_VERSION_HINT,
          packageFilename: null,
        });

        logInfo("installModelBundle command returned", {
          status: result.status,
        });

        if (currentRun !== runCounter.current) {
          logWarn("ignoring stale install result", {
            currentRun,
            activeRun: runCounter.current,
          });
          return;
        }

        if (result.status === "error") {
          throw new Error(result.error);
        }

        setResponse(result.data);
        setCorrelationId(result.data.correlationId);
        setUiCorrelationId(result.data.correlationId);
        activeCorrelationId.current = result.data.correlationId;
        setPhase("success");
        setStorePhase("success");
        setStalledForMs(null);
        logInfo("install completed", {
          version: result.data.version,
          appDataDir: result.data.appDataDir,
          cleanupDeleted: result.data.cleanupDeleted,
        });
      } catch (installError) {
        if (currentRun !== runCounter.current) {
          logWarn("ignoring stale install error", {
            currentRun,
            activeRun: runCounter.current,
          });
          return;
        }
        const normalized = normalizeError(installError);
        setError(normalized);
        setStoreError(normalized);
        setPhase("error");
        setStorePhase("error");
        setStalledForMs(null);
        logError("install failed", {
          error: normalized.message,
          errorCode: normalized.errorCode,
          errorPhase: normalized.phase,
        });
      }
    },
    [
      enabled,
      logError,
      logInfo,
      logWarn,
      setCorrelationId,
      setStoreError,
      setStorePhase,
    ],
  );

  const retry = useCallback(async () => {
    const retryPhase = toStoreRetryPhase(error?.phase ?? phase);
    if (!retryPhase || !canRetryPhase(retryPhase)) {
      logWarn("retry skipped", {
        retryPhase,
        canRetry: retryPhase ? canRetryPhase(retryPhase) : false,
      });
      return;
    }

    incrementRetry(retryPhase);
    logInfo("retry requested", { retryPhase });
    await runInstall(true);
  }, [
    canRetryPhase,
    error?.phase,
    incrementRetry,
    logInfo,
    logWarn,
    phase,
    runInstall,
  ]);

  const redownload = useCallback(async () => {
    logInfo("redownload requested");
    resetForRedownload();
    await runInstall(true);
  }, [logInfo, resetForRedownload, runInstall]);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    logInfo("subscribing to model bundle events");

    const startedPromise = listen<ModelBundleStartedEvent>(
      "model-bundle-started",
      (event) => {
        logDebug("raw model-bundle-started payload", {
          payload: event.payload as unknown,
        });
        const payloadCorrelationId =
          event.payload.correlationId ?? event.payload.correlation_id;
        if (!payloadCorrelationId) {
          logWarn("model-bundle-started missing correlation id", {
            payload: event.payload as unknown,
          });
          return;
        }

        if (
          activeCorrelationId.current &&
          payloadCorrelationId !== activeCorrelationId.current
        ) {
          return;
        }

        activeCorrelationId.current = payloadCorrelationId;
        setCorrelationId(payloadCorrelationId);
        setUiCorrelationId(payloadCorrelationId);
        setPhase("requesting_url");
        setStorePhase("requesting_url");
        logInfo("captured correlation id from started", {
          correlationId: payloadCorrelationId,
          eventPhase: event.payload.phase,
        });
      },
    );

    const progressPromise = listen<ModelBundleProgressEvent>(
      "download-progress",
      (event) => {
        logDebug("raw download-progress payload", {
          payload: event.payload as unknown,
        });
        const normalizedPayload = normalizeProgressEvent(event.payload);
        const payloadCorrelationId = normalizedPayload.correlationId;
        if (
          payloadCorrelationId &&
          activeCorrelationId.current &&
          payloadCorrelationId !== activeCorrelationId.current
        ) {
          return;
        }
        if (payloadCorrelationId && !activeCorrelationId.current) {
          activeCorrelationId.current = payloadCorrelationId;
          setCorrelationId(payloadCorrelationId);
          setUiCorrelationId(payloadCorrelationId);
          logInfo("captured correlation id from progress", {
            correlationId: payloadCorrelationId,
          });
        }

        lastProgressAtMs.current = Date.now();
        setStalledForMs(null);
        const nextPhase = toPhaseFromProgress(normalizedPayload.phase);
        if (lastLoggedPhase.current !== nextPhase) {
          lastLoggedPhase.current = nextPhase;
          logInfo("phase transition", { nextPhase });
        }

        if (
          normalizedPayload.phase === "download" &&
          typeof normalizedPayload.percent === "number"
        ) {
          const bucket = Math.floor(
            Math.max(0, Math.min(100, normalizedPayload.percent)) / 10,
          );
          if (bucket > lastDownloadPercentBucket.current) {
            lastDownloadPercentBucket.current = bucket;
            logInfo("download progress", {
              percent: Math.round(normalizedPayload.percent),
              downloadedBytes: normalizedPayload.downloadedBytes,
              totalBytes: normalizedPayload.totalBytes,
            });
          }
        }

        if (
          normalizedPayload.phase === "extract" &&
          typeof normalizedPayload.extractedCount === "number"
        ) {
          const extractedCount = normalizedPayload.extractedCount;
          if (
            extractedCount - lastExtractedCountLogged.current >= 25 ||
            extractedCount <= 1
          ) {
            lastExtractedCountLogged.current = extractedCount;
            logInfo("extract progress", {
              extractedCount: normalizedPayload.extractedCount,
              totalCount: normalizedPayload.totalCount,
              currentFile: normalizedPayload.currentFile,
            });
          }
        }

        setProgress(normalizedPayload);
        setPhase(nextPhase);
        setStorePhase(nextPhase);
      },
    );

    const errorPromise = listen<ModelBundleErrorEvent>(
      "model-bundle-error",
      (event) => {
        logDebug("raw model-bundle-error payload", {
          payload: event.payload as unknown,
        });
        const normalizedError = normalizeErrorEvent(event.payload);
        if (
          normalizedError.correlationId &&
          activeCorrelationId.current &&
          normalizedError.correlationId !== activeCorrelationId.current
        ) {
          return;
        }
        if (normalizedError.correlationId && !activeCorrelationId.current) {
          activeCorrelationId.current = normalizedError.correlationId;
          setCorrelationId(normalizedError.correlationId);
          setUiCorrelationId(normalizedError.correlationId);
          logInfo("captured correlation id from error", {
            correlationId: normalizedError.correlationId,
          });
        }

        logError("received model-bundle-error event", {
          eventPhase: normalizedError.phase,
          errorCode: normalizedError.errorCode,
          message: normalizedError.message,
          retryable: normalizedError.retryable,
        });
        setError(normalizedError);
        setStoreError(normalizedError);
        setPhase("error");
        setStorePhase("error");
        setStalledForMs(null);
      },
    );

    return () => {
      logInfo("unsubscribing from model bundle events");
      startedPromise.then((unlisten) => unlisten());
      progressPromise.then((unlisten) => unlisten());
      errorPromise.then((unlisten) => unlisten());
    };
  }, [
    enabled,
    logDebug,
    logError,
    logInfo,
    logWarn,
    setCorrelationId,
    setStoreError,
    setStorePhase,
  ]);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    logInfo("auto install trigger", { hasApiKey: Boolean(apiKey?.trim()) });
    runInstall().catch(() => undefined);
  }, [apiKey, enabled, logInfo, runInstall]);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    const interval = window.setInterval(() => {
      if (phase === "success" || phase === "error" || phase === "idle") {
        return;
      }

      const now = Date.now();
      const msSinceProgress = now - lastProgressAtMs.current;
      setStalledForMs(
        msSinceProgress >= STALL_WARN_AFTER_MS ? msSinceProgress : null,
      );
      if (msSinceProgress >= STALL_WARN_AFTER_MS) {
        logWarn("no progress event observed", {
          msSinceProgress,
          lastProgress: progress,
          error,
        });
      }
    }, STALL_CHECK_INTERVAL_MS);

    return () => {
      window.clearInterval(interval);
    };
  }, [enabled, error, logWarn, phase, progress]);

  const retryPhase = toStoreRetryPhase(error?.phase ?? phase);
  const canRetry =
    !!retryPhase && (error?.retryable ?? true) && canRetryPhase(retryPhase);
  const canRedownload = phase === "error";
  const shouldReturnToKey =
    phase === "error" &&
    (error?.phase === "requesting_url" ||
      error?.errorCode === "auth_invalid_key");

  return useMemo(
    () => ({
      phase,
      progress,
      error,
      response,
      correlationId,
      stalledForMs,
      canRetry,
      canRedownload,
      shouldReturnToKey,
      retry,
      redownload,
    }),
    [
      canRedownload,
      canRetry,
      correlationId,
      error,
      phase,
      progress,
      redownload,
      response,
      retry,
      shouldReturnToKey,
      stalledForMs,
    ],
  );
};
