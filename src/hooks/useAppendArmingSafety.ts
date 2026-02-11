import { useEffect, useRef } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useShallow } from "zustand/react/shallow";
import { useHistoryUiStore } from "@/stores/historyUiStore";

const ARM_TTL_MS = 60_000;

const backgroundEventMap: Array<{
  event: string;
  reason: "blur" | "minimize" | "hide";
}> = [
  { event: "tauri://blur", reason: "blur" },
  { event: "tauri://minimize", reason: "minimize" },
  { event: "tauri://window-minimized", reason: "minimize" },
  { event: "tauri://hide", reason: "hide" },
];

export const useAppendArmingSafety = () => {
  const appWindow = getCurrentWindow();
  const { activeRecordingId, armNonce, isInterviewMode } = useHistoryUiStore(
    useShallow((state) => ({
      activeRecordingId: state.activeRecordingId,
      armNonce: state.armNonce,
      isInterviewMode: state.isInterviewMode,
    })),
  );
  const timeoutRef = useRef<number | null>(null);

  useEffect(() => {
    if (activeRecordingId === null) {
      if (timeoutRef.current !== null) {
        window.clearTimeout(timeoutRef.current);
        timeoutRef.current = null;
      }
      return;
    }

    if (timeoutRef.current !== null) {
      window.clearTimeout(timeoutRef.current);
    }

    const capturedNonce = armNonce;
    timeoutRef.current = window.setTimeout(() => {
      const { activeRecordingId: currentId, armNonce: currentNonce } =
        useHistoryUiStore.getState();
      if (currentId === null || currentNonce !== capturedNonce) {
        return;
      }
      useHistoryUiStore.getState().disarmActiveIncident("ttl");
    }, ARM_TTL_MS);

    return () => {
      if (timeoutRef.current !== null) {
        window.clearTimeout(timeoutRef.current);
        timeoutRef.current = null;
      }
    };
  }, [activeRecordingId, armNonce, isInterviewMode]);

  useEffect(() => {
    const keepAlive = () => {
      const { activeRecordingId: currentId } = useHistoryUiStore.getState();
      if (currentId === null || document.hidden) {
        return;
      }
      useHistoryUiStore.getState().refreshArmTtl();
    };

    const handleBlur = () => {
      useHistoryUiStore.getState().disarmActiveIncident("blur");
    };

    const handleVisibilityChange = () => {
      if (document.hidden) {
        useHistoryUiStore.getState().disarmActiveIncident("hide");
      }
    };

    const handleWindowEvent = (reason: "blur" | "minimize" | "hide") => () => {
      useHistoryUiStore.getState().disarmActiveIncident(reason);
    };

    const removeListeners: Array<() => void> = [];

    window.addEventListener("mousedown", keepAlive, { passive: true });
    window.addEventListener("keydown", keepAlive);
    window.addEventListener("wheel", keepAlive, { passive: true });
    window.addEventListener("blur", handleBlur);
    document.addEventListener("visibilitychange", handleVisibilityChange);

    removeListeners.push(() => {
      window.removeEventListener("mousedown", keepAlive);
      window.removeEventListener("keydown", keepAlive);
      window.removeEventListener("wheel", keepAlive);
      window.removeEventListener("blur", handleBlur);
      document.removeEventListener("visibilitychange", handleVisibilityChange);
    });

    backgroundEventMap.forEach(({ event, reason }) => {
      appWindow
        .listen(event, handleWindowEvent(reason))
        .then((unlisten: () => void) => {
          removeListeners.push(() => {
            unlisten();
          });
        })
        .catch(() => {
          return;
        });
    });

    return () => {
      removeListeners.forEach((remove) => remove());
    };
  }, []);
};
