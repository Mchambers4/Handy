import React from "react";
import { useTranslation } from "react-i18next";
import ModelStatusButton from "../model-selector/ModelStatusButton";
import DownloadProgressDisplay from "../model-selector/DownloadProgressDisplay";
import TtsModelDropdown from "./TtsModelDropdown";
import { useTtsModels } from "@/hooks/useTtsModels";
import { useTtsStore } from "@/stores/ttsStore";

type TtsModelInfo = {
  id: string;
  display_name: string;
  language: string;
  installed: boolean;
  downloading: boolean;
  download_url?: string | null;
};

const TtsModelSelector: React.FC = () => {
  const { t } = useTranslation();
  const { fetchModels, fetchSettings, selectModel, downloadModel } =
    useTtsModels();
  const {
    availableModels,
    selectedModel,
    isDownloading,
    downloadProgress,
    setAvailableModels,
    setSelectedModel,
    setError,
  } = useTtsStore();

  const [isOpen, setIsOpen] = React.useState(false);
  const dropdownRef = React.useRef<HTMLDivElement | null>(null);

  const refresh = React.useCallback(async () => {
    try {
      const [models, settings] = await Promise.all([
        fetchModels(),
        fetchSettings(),
      ]);
      setAvailableModels(models as TtsModelInfo[]);
      setSelectedModel(settings.selected_model_id ?? null);
    } catch (error) {
      setError(`${error}`);
    }
  }, [
    fetchModels,
    fetchSettings,
    setAvailableModels,
    setSelectedModel,
    setError,
  ]);

  React.useEffect(() => {
    refresh();
  }, [refresh]);

  React.useEffect(() => {
    if (!isOpen) {
      return;
    }

    const handleClickOutside = (event: MouseEvent) => {
      if (
        dropdownRef.current &&
        !dropdownRef.current.contains(event.target as Node)
      ) {
        setIsOpen(false);
      }
    };

    document.addEventListener("mousedown", handleClickOutside);
    return () => document.removeEventListener("mousedown", handleClickOutside);
  }, [isOpen]);

  const handleSelectModel = async (modelId: string) => {
    try {
      await selectModel(modelId);
      setSelectedModel(modelId);
      setIsOpen(false);
    } catch (error) {
      setError(`${error}`);
    }
  };

  const handleDownloadModel = async (modelId: string) => {
    try {
      await downloadModel(modelId);
      await refresh();
    } catch (error) {
      setError(`${error}`);
    }
  };

  const currentModel = availableModels.find(
    (model) => model.id === selectedModel,
  );
  const displayText = isDownloading
    ? t("ttsSelector.downloading")
    : (currentModel?.display_name ?? t("ttsSelector.notSelected"));

  return (
    <>
      <div className="relative" ref={dropdownRef}>
        <ModelStatusButton
          status={
            isDownloading ? "downloading" : currentModel ? "ready" : "unloaded"
          }
          displayText={displayText}
          isDropdownOpen={isOpen}
          onClick={() => setIsOpen((prev) => !prev)}
        />
        {isOpen ? (
          <TtsModelDropdown
            models={availableModels}
            selectedModel={selectedModel}
            downloadProgress={downloadProgress}
            onSelectModel={handleSelectModel}
            onDownloadModel={handleDownloadModel}
          />
        ) : null}
      </div>
      <DownloadProgressDisplay
        downloadProgress={downloadProgress}
        downloadStats={{}}
      />
    </>
  );
};

export default TtsModelSelector;
