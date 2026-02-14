import React from "react";
import { getVersion } from "@tauri-apps/api/app";

import ModelSelector from "../model-selector";
import LlmModelSelector from "../llm-model-selector";
import TtsModelSelector from "../tts-model-selector";
import UpdateChecker from "../update-checker/UpdateChecker";
import { useSettings } from "@/hooks/useSettings";

const Footer: React.FC = () => {
  const { settings } = useSettings();
  const isDebugMode = settings?.debug_mode ?? false;
  const [version, setVersion] = React.useState<string>("");

  React.useEffect(() => {
    if (!isDebugMode) {
      return;
    }

    let mounted = true;
    const loadVersion = async () => {
      try {
        const appVersion = await getVersion();
        if (mounted) {
          setVersion(appVersion);
        }
      } catch (error) {
        console.warn("Failed to load app version:", error);
      }
    };

    loadVersion();

    return () => {
      mounted = false;
    };
  }, [isDebugMode]);

  return (
    <div className="w-full border-t border-mid-gray/20 pt-3">
      <div className="flex items-center justify-between text-xs px-4 pb-3 text-text/60 gap-3">
        <div className="flex items-center gap-4">
          {isDebugMode && version ? (
            <span className="tabular-nums">{version}</span>
          ) : null}
          {isDebugMode ? <UpdateChecker /> : null}
          {isDebugMode ? (
            <>
              <ModelSelector />
              <LlmModelSelector />
              <TtsModelSelector />
            </>
          ) : null}
        </div>
      </div>
    </div>
  );
};

export default Footer;
