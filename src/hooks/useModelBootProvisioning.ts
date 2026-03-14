import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { modelBootClient } from "@/lib/modelBootClient";
import type { BootStatus, ProvisioningState } from "@/lib/types";
import type { ModelCategory, ProvisioningCategoryState } from "@/lib/types";

interface UseModelBootProvisioningState {
  loading: boolean;
  error: string | null;
  bootStatus: BootStatus | null;
  provisioningState: ProvisioningState | null;
  isReady: boolean;
  retry: () => Promise<void>;
}

interface DownloadProgressEvent {
  downloaded: number;
  total: number;
  percentage: number;
}

const clampPercent = (value: number): number =>
  Math.min(100, Math.max(0, value));

const mergeCategoriesWithProgress = (
  incomingCategories: ProvisioningCategoryState[],
  previousCategories: ProvisioningCategoryState[] | undefined,
): ProvisioningCategoryState[] => {
  if (!previousCategories?.length) {
    return incomingCategories.map((category) =>
      category.status === "ready" && category.progressPercent == null
        ? {
            ...category,
            progressPercent: 100,
          }
        : category,
    );
  }

  const previousByCategory = new Map(
    previousCategories.map((category) => [category.category, category]),
  );

  return incomingCategories.map((category) => {
    const previous = previousByCategory.get(category.category);

    if (!previous) {
      return category.status === "ready" && category.progressPercent == null
        ? {
            ...category,
            progressPercent: 100,
          }
        : category;
    }

    if (category.status === "ready") {
      return {
        ...category,
        progressPercent: category.progressPercent ?? 100,
      };
    }

    if (
      category.status === "downloading" &&
      previous.status === "downloading" &&
      category.progressPercent == null
    ) {
      return {
        ...category,
        progressPercent: previous.progressPercent,
        downloadedBytes: previous.downloadedBytes,
        totalBytes: previous.totalBytes,
      };
    }

    return category;
  });
};

const withCategoryDownloadProgress = (
  categories: ProvisioningCategoryState[],
  categoryToUpdate: ModelCategory,
  progress: DownloadProgressEvent,
): ProvisioningCategoryState[] => {
  return categories.map((category) => {
    if (category.category !== categoryToUpdate) {
      return category;
    }

    if (category.status === "ready" || category.status === "failed") {
      return category;
    }

    return {
      ...category,
      status: "downloading",
      progressPercent: clampPercent(progress.percentage),
      downloadedBytes: progress.downloaded,
      totalBytes: progress.total > 0 ? progress.total : category.totalBytes,
    };
  });
};

export const useModelBootProvisioning = (
  enabled: boolean,
): UseModelBootProvisioningState => {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [bootStatus, setBootStatus] = useState<BootStatus | null>(null);
  const [provisioningState, setProvisioningState] =
    useState<ProvisioningState | null>(null);
  const startRequestedRef = useRef(false);

  const applyProgressUpdate = useCallback(
    (category: ModelCategory, progress: DownloadProgressEvent) => {
      setProvisioningState((previous) => {
        if (!previous) {
          return previous;
        }

        return {
          ...previous,
          categories: withCategoryDownloadProgress(
            previous.categories,
            category,
            progress,
          ),
        };
      });

      setBootStatus((previous) => {
        if (!previous) {
          return previous;
        }

        return {
          ...previous,
          categories: withCategoryDownloadProgress(
            previous.categories,
            category,
            progress,
          ),
        };
      });
    },
    [],
  );

  const refresh = useCallback(async () => {
    if (!enabled) {
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const status = await modelBootClient.getStatus();
      setBootStatus((previous) => ({
        ...status,
        categories: mergeCategoriesWithProgress(
          status.categories,
          previous?.categories,
        ),
      }));

      if (!status.requiresProvisioning) {
        setProvisioningState((previous) =>
          previous
            ? { ...previous, bootPhase: "ready", categories: status.categories }
            : {
                sessionId: "ready",
                bootPhase: "ready",
                categories: status.categories,
                canRetry: false,
              },
        );
        return;
      }

      const state = await modelBootClient.getProvisioningState();
      setProvisioningState((previous) => ({
        ...state,
        categories: mergeCategoriesWithProgress(
          state.categories,
          previous?.categories,
        ),
      }));

      const shouldStart =
        !startRequestedRef.current &&
        state.bootPhase !== "provisioning" &&
        state.bootPhase !== "ready";

      if (shouldStart) {
        startRequestedRef.current = true;
        await modelBootClient.startProvisioning();
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoading(false);
    }
  }, [enabled]);

  const retry = useCallback(async () => {
    startRequestedRef.current = true;
    setError(null);
    await modelBootClient.retryFailedProvisioning();
    await refresh();
  }, [refresh]);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    refresh();
  }, [enabled, refresh]);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    let mounted = true;
    const unlistenPromise = listen<ProvisioningState>(
      "model-provisioning-state-changed",
      (event) => {
        if (!mounted) {
          return;
        }
        setProvisioningState((previous) => ({
          ...event.payload,
          categories: mergeCategoriesWithProgress(
            event.payload.categories,
            previous?.categories,
          ),
        }));
      },
    );

    return () => {
      mounted = false;
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, [enabled]);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    const unlistenPromises = [
      listen<DownloadProgressEvent>("model-download-progress", (event) => {
        applyProgressUpdate("stt", event.payload);
      }),
      listen<DownloadProgressEvent>("llm-model-download-progress", (event) => {
        applyProgressUpdate("llm", event.payload);
      }),
      listen<DownloadProgressEvent>("tts-download-progress", (event) => {
        applyProgressUpdate("tts", event.payload);
      }),
    ];

    return () => {
      unlistenPromises.forEach((unlistenPromise) => {
        unlistenPromise.then((unlisten) => unlisten());
      });
    };
  }, [applyProgressUpdate, enabled]);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    const interval = setInterval(() => {
      refresh().catch(() => undefined);
    }, 2000);

    return () => clearInterval(interval);
  }, [enabled, refresh]);

  const isReady = useMemo(() => {
    if (!enabled) {
      return false;
    }

    if (provisioningState?.bootPhase === "ready") {
      return true;
    }

    if (bootStatus && !bootStatus.requiresProvisioning) {
      return true;
    }

    return false;
  }, [bootStatus, enabled, provisioningState]);

  return {
    loading,
    error,
    bootStatus,
    provisioningState,
    isReady,
    retry,
  };
};
