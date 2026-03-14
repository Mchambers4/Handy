import React from "react";
import { getVersion } from "@tauri-apps/api/app";
import { useTranslation } from "react-i18next";

import UpdateChecker from "../update-checker/UpdateChecker";
import { useSettings } from "@/hooks/useSettings";
import { commands } from "@/bindings";

type IndicatorTone = "green" | "yellow" | "red";

type DebugIndicator = {
  id: "stt" | "llm" | "tts";
  tone: IndicatorTone;
};

const AGENCY_HEALTH_CHECK_INTERVAL_MS = 5 * 60 * 1000;
const AGENCY_HEALTH_REQUEST_TIMEOUT_MS = 10 * 1000;

const indicatorDotClass = (tone: IndicatorTone): string => {
  if (tone === "green") {
    return "bg-green-500";
  }

  if (tone === "red") {
    return "bg-red-500";
  }

  return "bg-yellow-500";
};

const statusToneFromLifecycle = (status: string | undefined): IndicatorTone => {
  if (status === "ready") {
    return "green";
  }

  if (status === "failed") {
    return "red";
  }

  return "yellow";
};

const Footer: React.FC = () => {
  const { t } = useTranslation();
  const { settings } = useSettings();
  const isDebugMode = settings?.debug_mode ?? false;
  const [version, setVersion] = React.useState<string>("");
  const [agencyHealthTone, setAgencyHealthTone] =
    React.useState<IndicatorTone>("green");
  const [indicators, setIndicators] = React.useState<DebugIndicator[]>([
    { id: "stt", tone: "yellow" },
    { id: "llm", tone: "yellow" },
    { id: "tts", tone: "yellow" },
  ]);

  const isAgencyMode =
    settings?.tts_provider_mode === "external" &&
    settings?.post_process_provider_id === "custom";
  const agencyName = settings?.agency?.trim() ?? "";
  const showAgencyName = isAgencyMode && agencyName.length > 0;
  const healthUrl =
    (import.meta.env.BP_HEALTH_URL as string | undefined)?.trim() ?? "";

  React.useEffect(() => {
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
  }, []);

  React.useEffect(() => {
    if (!isDebugMode) {
      return;
    }

    let mounted = true;

    const refreshModelIndicators = async () => {
      try {
        const result = await commands.modelBootStatus();
        if (!mounted || result.status !== "ok") {
          return;
        }

        const nextIndicators: DebugIndicator[] = [
          {
            id: "stt",
            tone: statusToneFromLifecycle(
              result.data.categories.find(
                (category) => category.category === "stt",
              )?.status,
            ),
          },
          {
            id: "llm",
            tone: statusToneFromLifecycle(
              result.data.categories.find(
                (category) => category.category === "llm",
              )?.status,
            ),
          },
          {
            id: "tts",
            tone: statusToneFromLifecycle(
              result.data.categories.find(
                (category) => category.category === "tts",
              )?.status,
            ),
          },
        ];

        setIndicators(nextIndicators);
      } catch (error) {
        console.warn("Failed to refresh footer model indicators:", error);
      }
    };

    void refreshModelIndicators();
    const interval = window.setInterval(() => {
      void refreshModelIndicators();
    }, 5000);

    return () => {
      mounted = false;
      window.clearInterval(interval);
    };
  }, [isDebugMode]);

  React.useEffect(() => {
    if (!showAgencyName || !isDebugMode) {
      return;
    }

    if (!healthUrl) {
      setAgencyHealthTone("green");
      return;
    }

    let mounted = true;
    let missedChecks = 0;

    const updateToneFromMisses = () => {
      if (!mounted) {
        return;
      }

      if (missedChecks >= 2) {
        setAgencyHealthTone("red");
        return;
      }

      if (missedChecks === 1) {
        setAgencyHealthTone("yellow");
        return;
      }

      setAgencyHealthTone("green");
    };

    const checkHealth = async () => {
      const controller = new AbortController();
      const timeout = window.setTimeout(() => {
        controller.abort();
      }, AGENCY_HEALTH_REQUEST_TIMEOUT_MS);

      try {
        const response = await fetch(healthUrl, {
          method: "GET",
          signal: controller.signal,
          cache: "no-store",
        });

        if (response.ok) {
          missedChecks = 0;
        } else {
          missedChecks += 1;
        }
      } catch {
        missedChecks += 1;
      } finally {
        window.clearTimeout(timeout);
        updateToneFromMisses();
      }
    };

    void checkHealth();
    const interval = window.setInterval(() => {
      void checkHealth();
    }, AGENCY_HEALTH_CHECK_INTERVAL_MS);

    return () => {
      mounted = false;
      window.clearInterval(interval);
    };
  }, [healthUrl, isDebugMode, showAgencyName]);

  return (
    <div className="w-full border-t border-mid-gray/20 pt-3">
      <div className="flex items-center justify-between text-xs px-4 pb-3 text-text/60 gap-3">
        <div className="flex items-center gap-4 min-w-0">
          {version ? <span className="tabular-nums">{version}</span> : null}
        </div>

        <div className="flex items-center gap-4 min-w-0 justify-end">
          {!isDebugMode ? <UpdateChecker variant="availableOnly" /> : null}

          {isDebugMode ? (
            <div
              className="flex items-center gap-3"
              aria-label="footer-debug-model-indicators"
            >
              {indicators.map((indicator) => (
                <div
                  key={indicator.id}
                  className="flex items-center gap-1.5 text-text/70"
                >
                  <span
                    aria-hidden="true"
                    className={`h-2 w-2 rounded-full ${indicatorDotClass(indicator.tone)}`}
                  />
                  <span className="font-medium">
                    {t(`footer.${indicator.id}`)}
                  </span>
                </div>
              ))}
            </div>
          ) : null}

          {showAgencyName ? (
            <div className="flex items-center gap-2 text-text/70 max-w-[28ch]">
              {isDebugMode ? (
                <span
                  aria-hidden="true"
                  className={`h-2 w-2 rounded-full ${indicatorDotClass(agencyHealthTone)}`}
                />
              ) : null}
              <span className="truncate" title={agencyName}>
                {agencyName}
              </span>
            </div>
          ) : null}
        </div>
      </div>
    </div>
  );
};

export default Footer;
