import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { modelBootClient } from "@/lib/modelBootClient";
import type { BootStatus, ProvisioningState } from "@/lib/types";

interface UseModelBootProvisioningState {
  loading: boolean;
  error: string | null;
  bootStatus: BootStatus | null;
  provisioningState: ProvisioningState | null;
  isReady: boolean;
  retry: () => Promise<void>;
}

export const useModelBootProvisioning = (
  enabled: boolean,
): UseModelBootProvisioningState => {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [bootStatus, setBootStatus] = useState<BootStatus | null>(null);
  const [provisioningState, setProvisioningState] =
    useState<ProvisioningState | null>(null);
  const startRequestedRef = useRef(false);

  const refresh = useCallback(async () => {
    if (!enabled) {
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const status = await modelBootClient.getStatus();
      setBootStatus(status);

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
      setProvisioningState(state);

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
        setProvisioningState(event.payload);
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
