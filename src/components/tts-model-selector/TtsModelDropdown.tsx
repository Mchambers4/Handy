import React from "react";
import { useTranslation } from "react-i18next";

type TtsModelInfo = {
  id: string;
  display_name: string;
  language: string;
  installed: boolean;
  downloading: boolean;
  download_url?: string | null;
};

type TtsDownloadProgress = {
  model_id: string;
  downloaded: number;
  total: number;
  percentage: number;
};

interface TtsModelDropdownProps {
  models: TtsModelInfo[];
  selectedModel: string | null;
  downloadProgress: Record<string, TtsDownloadProgress>;
  onSelectModel: (modelId: string) => void;
  onDownloadModel: (modelId: string) => void;
}

const TtsModelDropdown: React.FC<TtsModelDropdownProps> = ({
  models,
  selectedModel,
  downloadProgress,
  onSelectModel,
  onDownloadModel,
}) => {
  const { t } = useTranslation();
  const installed = models.filter((model) => model.installed);
  const downloadable = models.filter((model) => !model.installed);

  return (
    <div className="absolute bottom-full start-0 mb-2 w-72 bg-background border border-mid-gray/20 rounded-lg shadow-lg py-2 z-50">
      {installed.length > 0 ? (
        <div>
          <div className="px-3 py-1 text-xs font-medium text-text/80 border-b border-mid-gray/10">
            {t("ttsSelector.installed")}
          </div>
          {installed.map((model) => (
            <button
              key={model.id}
              type="button"
              className={`w-full px-3 py-2 text-start hover:bg-mid-gray/10 transition-colors ${selectedModel === model.id ? "bg-logo-primary/10 text-logo-primary" : ""}`}
              onClick={() => onSelectModel(model.id)}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-sm truncate">{model.display_name}</span>
                {selectedModel === model.id ? (
                  <span className="text-xs">{t("ttsSelector.active")}</span>
                ) : null}
              </div>
              <div className="text-xs text-text/50 mt-1">{model.language}</div>
            </button>
          ))}
        </div>
      ) : null}

      {downloadable.length > 0 ? (
        <div>
          {installed.length > 0 ? (
            <div className="border-t border-mid-gray/10 my-1" />
          ) : null}
          <div className="px-3 py-1 text-xs font-medium text-text/80">
            {t("ttsSelector.available")}
          </div>
          {downloadable.map((model) => {
            const progress = downloadProgress[model.id];
            const isDownloading =
              (progress && progress.percentage < 100) || model.downloading;

            return (
              <button
                key={model.id}
                type="button"
                className="w-full px-3 py-2 text-start hover:bg-mid-gray/10 transition-colors"
                onClick={() => onDownloadModel(model.id)}
                disabled={isDownloading}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="text-sm truncate">{model.display_name}</span>
                  <span className="text-xs text-logo-primary">
                    {isDownloading
                      ? `${Math.round(progress?.percentage ?? 0)}%`
                      : t("ttsSelector.download")}
                  </span>
                </div>
                <div className="text-xs text-text/50 mt-1">
                  {model.language}
                </div>
              </button>
            );
          })}
        </div>
      ) : null}
    </div>
  );
};

export default TtsModelDropdown;
