import React, { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";
import { produce } from "immer";
import type { LlmModelInfo } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { useLlmModels } from "@/hooks/useLlmModels";
import ModelStatusButton from "../model-selector/ModelStatusButton";
import DownloadProgressDisplay from "../model-selector/DownloadProgressDisplay";
import LlmModelDropdown from "./LlmModelDropdown";

interface DownloadProgress {
  model_id: string;
  downloaded: number;
  total: number;
  percentage: number;
}

interface DownloadStats {
  startTime: number;
  lastUpdate: number;
  totalDownloaded: number;
  speed: number;
}

type LlmModelStatus = "ready" | "downloading" | "error" | "unloaded" | "none";
type LlamaServerStatus = "none" | "active" | "idle";

const LlmModelSelector: React.FC = () => {
  const { t } = useTranslation();
  const { settings } = useSettings();
  const {
    fetchModels,
    fetchCurrentModel,
    setActiveModel,
    downloadModel,
    deleteModel,
  } = useLlmModels();
  const [models, setModels] = useState<LlmModelInfo[]>([]);
  const [currentModelId, setCurrentModelId] = useState<string>("");
  const [modelError, setModelError] = useState<string | null>(null);
  const [isDropdownOpen, setIsDropdownOpen] = useState(false);
  const [downloadProgress, setDownloadProgress] = useState<
    Record<string, DownloadProgress>
  >({});
  const [downloadStats, setDownloadStats] = useState<
    Record<string, DownloadStats>
  >({});
  const [serverStatus, setServerStatus] = useState<LlamaServerStatus>("none");
  const dropdownRef = useRef<HTMLDivElement | null>(null);

  const refreshModels = async () => {
    try {
      const result = await fetchModels();
      if (result.status === "ok") {
        setModels(result.data);
      }
    } catch (err) {
      console.error("Failed to load LLM models:", err);
    }
  };

  const refreshCurrentModel = async () => {
    try {
      const result = await fetchCurrentModel();
      if (result.status === "ok") {
        setCurrentModelId(result.data || "");
      }
    } catch (err) {
      console.error("Failed to load current LLM model:", err);
    }
  };

  useEffect(() => {
    refreshModels();
    refreshCurrentModel();

    let active = true;
    const pollServerStatus = async () => {
      try {
        const status = await invoke<string>("get_llama_server_status_command");
        if (active) {
          if (status === "active" || status === "idle") {
            setServerStatus(status);
          } else {
            setServerStatus("none");
          }
        }
      } catch {
        if (active) {
          setServerStatus("none");
        }
      }
    };

    pollServerStatus();
    const statusPollInterval = window.setInterval(pollServerStatus, 350);

    const downloadProgressUnlisten = listen<DownloadProgress>(
      "llm-model-download-progress",
      (event) => {
        const progress = event.payload;
        setDownloadProgress(
          produce((state) => {
            state[progress.model_id] = progress;
          }),
        );

        const now = Date.now();
        setDownloadStats(
          produce((stats) => {
            const current = stats[progress.model_id];

            if (!current) {
              stats[progress.model_id] = {
                startTime: now,
                lastUpdate: now,
                totalDownloaded: progress.downloaded,
                speed: 0,
              };
            } else {
              const timeDiff = (now - current.lastUpdate) / 1000;
              const bytesDiff = progress.downloaded - current.totalDownloaded;

              if (timeDiff > 0.5) {
                const currentSpeed = bytesDiff / (1024 * 1024) / timeDiff;
                const validCurrentSpeed = Math.max(0, currentSpeed);
                const smoothedSpeed =
                  current.speed > 0
                    ? current.speed * 0.8 + validCurrentSpeed * 0.2
                    : validCurrentSpeed;

                stats[progress.model_id] = {
                  startTime: current.startTime,
                  lastUpdate: now,
                  totalDownloaded: progress.downloaded,
                  speed: Math.max(0, smoothedSpeed),
                };
              }
            }
          }),
        );
      },
    );

    const downloadCompleteUnlisten = listen<string>(
      "llm-model-download-complete",
      (event) => {
        const modelId = event.payload;
        setDownloadProgress(
          produce((progress) => {
            delete progress[modelId];
          }),
        );
        setDownloadStats(
          produce((stats) => {
            delete stats[modelId];
          }),
        );
        refreshModels();
      },
    );

    const selectionChangedUnlisten = listen<string>(
      "llm-model-selection-changed",
      (event) => {
        setCurrentModelId(event.payload || "");
      },
    );

    return () => {
      active = false;
      window.clearInterval(statusPollInterval);
      downloadProgressUnlisten.then((fn) => fn());
      downloadCompleteUnlisten.then((fn) => fn());
      selectionChangedUnlisten.then((fn) => fn());
    };
  }, []);

  useEffect(() => {
    if (!isDropdownOpen) {
      return;
    }

    const handleClickOutside = (event: MouseEvent) => {
      if (
        dropdownRef.current &&
        !dropdownRef.current.contains(event.target as Node)
      ) {
        setIsDropdownOpen(false);
      }
    };

    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setIsDropdownOpen(false);
      }
    };

    document.addEventListener("mousedown", handleClickOutside);
    document.addEventListener("keydown", handleKeyDown);

    return () => {
      document.removeEventListener("mousedown", handleClickOutside);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [isDropdownOpen]);

  useEffect(() => {
    if (!settings?.debug_mode && isDropdownOpen) {
      setIsDropdownOpen(false);
    }
  }, [isDropdownOpen, settings?.debug_mode]);

  const getCurrentModel = () => {
    return models.find((model) => model.id === currentModelId);
  };

  const getModelStatus = (): LlmModelStatus => {
    if (modelError) {
      return "error";
    }

    const progressValues = Object.values(downloadProgress);
    if (progressValues.length > 0) {
      return "downloading";
    }

    const current = getCurrentModel();
    if (current?.is_downloaded) {
      return "ready";
    }

    const hasDownloaded = models.some((model) => model.is_downloaded);
    if (!hasDownloaded) {
      return "none";
    }

    return "unloaded";
  };

  const getModelDisplayText = (): string => {
    const progressValues = Object.values(downloadProgress);
    if (progressValues.length > 0) {
      if (progressValues.length === 1) {
        const progress = progressValues[0];
        const percentage = Math.max(
          0,
          Math.min(100, Math.round(progress.percentage)),
        );
        return t("modelSelector.downloading", { percentage });
      }
      return t("modelSelector.downloadingMultiple", {
        count: progressValues.length,
      });
    }

    const current = getCurrentModel();
    if (current?.is_downloaded) {
      return current.name;
    }

    return t("modelSelector.modelUnloaded");
  };

  const handleModelSelect = async (modelId: string) => {
    try {
      setCurrentModelId(modelId);
      setModelError(null);
      const result = await setActiveModel(modelId);
      if (result.status === "error") {
        setModelError(result.error);
      }
    } catch (err) {
      setModelError(`${err}`);
    }
  };

  const handleModelDownload = async (modelId: string) => {
    try {
      setModelError(null);
      const result = await downloadModel(modelId);
      if (result.status === "error") {
        setModelError(result.error);
      }
    } catch (err) {
      setModelError(`${err}`);
    }
  };

  const handleModelDelete = async (modelId: string) => {
    try {
      setModelError(null);
      const result = await deleteModel(modelId);
      if (result.status === "error") {
        setModelError(result.error);
        return;
      }
      await refreshModels();
      await refreshCurrentModel();
    } catch (err) {
      setModelError(`${err}`);
    }
  };

  const showDropdown = settings?.debug_mode ?? false;
  const modelStatus = getModelStatus();
  const indicatorStatus =
    serverStatus === "active"
      ? "active"
      : serverStatus === "idle"
        ? "idle"
        : "inactive";

  return (
    <>
      <div className="relative" ref={dropdownRef}>
        <ModelStatusButton
          status={indicatorStatus}
          displayText={getModelDisplayText()}
          showCaret={showDropdown}
          showText={showDropdown}
          showIndicator
          isDropdownOpen={isDropdownOpen}
          onClick={
            showDropdown ? () => setIsDropdownOpen((prev) => !prev) : undefined
          }
        />
        {showDropdown && isDropdownOpen ? (
          <LlmModelDropdown
            models={models}
            currentModelId={currentModelId}
            downloadProgress={downloadProgress}
            onModelSelect={handleModelSelect}
            onModelDownload={handleModelDownload}
            onModelDelete={handleModelDelete}
            onError={setModelError}
          />
        ) : null}
      </div>

      <DownloadProgressDisplay
        downloadProgress={downloadProgress}
        downloadStats={downloadStats}
      />
    </>
  );
};

export default LlmModelSelector;
