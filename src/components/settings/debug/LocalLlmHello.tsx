import React, { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { SettingContainer } from "@/components/ui/SettingContainer";
import { TextDisplay } from "@/components/ui/TextDisplay";

export const LocalLlmHello: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const currentModelPath = (getSetting("local_llm_hello_model_path") as
    | string
    | null
    | undefined) ?? "";

  const [modelPath, setModelPath] = useState(currentModelPath);
  const [output, setOutput] = useState("");
  const [meta, setMeta] = useState("");
  const [status, setStatus] = useState<"idle" | "running" | "success" | "error">(
    "idle",
  );
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setModelPath(currentModelPath ?? "");
  }, [currentModelPath]);

  const statusLabel = useMemo(() => {
    if (status === "running") {
      return t("settings.debug.localLlmHello.statusRunning");
    }
    if (status === "success") {
      return t("settings.debug.localLlmHello.statusSuccess");
    }
    if (status === "error") {
      return t("settings.debug.localLlmHello.statusError");
    }
    return "";
  }, [status, t]);

  const handleModelPathBlur = async () => {
    const trimmed = modelPath.trim();
    await updateSetting("local_llm_hello_model_path", trimmed || null);
  };

  const handleRun = async () => {
    setStatus("running");
    setError(null);
    setOutput("");
    setMeta("");

    try {
      const result = await commands.runLocalLlmHello(null);
      if (result.status === "ok") {
        setOutput(result.data.text);
        setMeta(
          t("settings.debug.localLlmHello.meta", {
            tokens: result.data.tokens_generated,
            elapsed: result.data.elapsed_ms,
          }),
        );
        setStatus("success");
      } else {
        setError(result.error);
        setStatus("error");
      }
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      setError(message);
      setStatus("error");
    }
  };

  const isBusy = status === "running";
  const isPathUpdating = isUpdating("local_llm_hello_model_path");
  const showError = status === "error" && error;

  return (
    <div className="space-y-2">
      <SettingContainer
        title={t("settings.debug.localLlmHello.modelPathTitle")}
        description={t("settings.debug.localLlmHello.modelPathDescription")}
        descriptionMode="tooltip"
        grouped={true}
        layout="horizontal"
      >
        <Input
          type="text"
          value={modelPath}
          onChange={(event) => setModelPath(event.target.value)}
          onBlur={handleModelPathBlur}
          placeholder={t("settings.debug.localLlmHello.modelPathPlaceholder")}
          variant="compact"
          disabled={isBusy || isPathUpdating}
          className="min-w-[320px]"
        />
      </SettingContainer>

      <SettingContainer
        title={t("settings.debug.localLlmHello.title")}
        description={t("settings.debug.localLlmHello.description")}
        descriptionMode="tooltip"
        grouped={true}
        layout="horizontal"
      >
        <div className="flex flex-col items-end gap-1">
          <Button
            type="button"
            onClick={handleRun}
            disabled={isBusy || isPathUpdating}
            size="sm"
          >
            {t("settings.debug.localLlmHello.runButton")}
          </Button>
          {statusLabel && (
            <span className="text-xs text-mid-gray">{statusLabel}</span>
          )}
        </div>
      </SettingContainer>

      <TextDisplay
        label={t("settings.debug.localLlmHello.outputTitle")}
        description={t("settings.debug.localLlmHello.outputDescription")}
        value={output}
        grouped={true}
        monospace={true}
        placeholder={t("settings.debug.localLlmHello.outputPlaceholder")}
        copyable={true}
      />

      {meta && (
        <div className="px-4 text-xs text-mid-gray">{meta}</div>
      )}

      {showError && (
        <div className="px-4 text-xs text-red-500">
          {t("settings.debug.localLlmHello.errorPrefix")} {error}
        </div>
      )}
    </div>
  );
};
