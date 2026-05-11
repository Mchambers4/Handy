import { useEffect, useState, useRef, useCallback } from "react";
import { Toaster, toast } from "sonner";
import { listen } from "@tauri-apps/api/event";
import { useTranslation } from "react-i18next";
import { platform } from "@tauri-apps/plugin-os";
import {
  checkAccessibilityPermission,
  checkMicrophonePermission,
} from "tauri-plugin-macos-permissions-api";
import "./App.css";
import AccessibilityPermissions from "./components/AccessibilityPermissions";
import Footer from "./components/footer";
import {
  AccessibilityOnboarding,
  BootGate,
  PartnerKeyOnboarding,
} from "./components/onboarding";
import { Sidebar, SidebarSection, SECTIONS_CONFIG } from "./components/Sidebar";
import { useSettings } from "./hooks/useSettings";
import { useSettingsStore } from "./stores/settingsStore";
import { commands } from "@/bindings";
import { useHistoryUiStore } from "@/stores/historyUiStore";
import { getLanguageDirection, initializeRTL } from "@/lib/utils/rtl";
import { REPLAY_ONBOARDING_EVENT } from "@/lib/constants/uiEvents";

type OnboardingStep = "partnerKey" | "accessibility" | "boot" | "done";

type QuickHotkeyInterviewActivationPayload = {
  recording_id: number;
  qa_thread_id: string;
};

const isSectionEnabled = (section: SidebarSection, settings: any) =>
  SECTIONS_CONFIG[section]?.enabled(settings ?? {}) ?? false;

const renderSettingsContent = (section: SidebarSection, settings: any) => {
  const ActiveComponent = isSectionEnabled(section, settings)
    ? SECTIONS_CONFIG[section].component
    : SECTIONS_CONFIG.general.component;
  return <ActiveComponent />;
};

function App() {
  const { i18n } = useTranslation();
  const [onboardingStep, setOnboardingStep] = useState<OnboardingStep | null>(
    null,
  );
  const [hasRequiredApiKeys, setHasRequiredApiKeys] = useState(false);
  const [onboardingPartnerKey, setOnboardingPartnerKey] = useState<
    string | null
  >(null);
  const [bootRequiresProvisioning, setBootRequiresProvisioning] =
    useState(false);
  const [currentSection, setCurrentSection] =
    useState<SidebarSection>("general");
  const { settings, updateSetting, getTtsProviderSettings } = useSettings();
  const direction = getLanguageDirection(i18n.language);
  const refreshAudioDevices = useSettingsStore(
    (state) => state.refreshAudioDevices,
  );
  const refreshOutputDevices = useSettingsStore(
    (state) => state.refreshOutputDevices,
  );
  const hasCompletedPostOnboardingInit = useRef(false);
  const isFullWidthSection = currentSection === "logs";

  useEffect(() => {
    if (!isSectionEnabled(currentSection, settings)) {
      setCurrentSection("general");
    }
  }, [currentSection, settings]);

  useEffect(() => {
    checkOnboardingStatus();
  }, []);

  // Initialize RTL direction when language changes
  useEffect(() => {
    initializeRTL(i18n.language);
  }, [i18n.language]);

  // Initialize Enigo, shortcuts, and refresh audio devices when main app loads
  useEffect(() => {
    if (onboardingStep === "done" && !hasCompletedPostOnboardingInit.current) {
      hasCompletedPostOnboardingInit.current = true;
      Promise.all([
        commands.initializeEnigo(),
        commands.initializeShortcuts(),
      ]).catch((e) => {
        console.warn("Failed to initialize:", e);
      });
      refreshAudioDevices();
      refreshOutputDevices();
    }
  }, [onboardingStep, refreshAudioDevices, refreshOutputDevices]);

  // Handle keyboard shortcuts for debug mode toggle
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      // Check for Ctrl+Shift+D (Windows/Linux) or Cmd+Shift+D (macOS)
      const isDebugShortcut =
        event.shiftKey &&
        event.key.toLowerCase() === "d" &&
        (event.ctrlKey || event.metaKey);

      if (isDebugShortcut) {
        event.preventDefault();
        const currentDebugMode = settings?.debug_mode ?? false;
        updateSetting("debug_mode", !currentDebugMode);
      }
    };

    // Add event listener when component mounts
    document.addEventListener("keydown", handleKeyDown);

    // Cleanup event listener when component unmounts
    return () => {
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [settings?.debug_mode, updateSetting]);

  useEffect(() => {
    const unlistenPromise = listen<{ message?: string }>(
      "tts-error",
      (event) => {
        const message = event.payload?.message ?? "Unknown TTS error";
        toast.error(`TTS: ${message}`);
        console.error("TTS error:", message);
      },
    );

    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    const unlistenPromise = listen<{ message?: string }>(
      "model-provisioning-runtime-missing",
      (event) => {
        const message =
          event.payload?.message ?? i18n.t("bootProvisioning.runtimeMissing");
        toast.error(message);
        setOnboardingStep("boot");
      },
    );

    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, [i18n]);

  useEffect(() => {
    const unlistenPromise = listen("quick-hotkey-open-history", () => {
      setCurrentSection("history");
    });

    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    const unlistenPromise = listen<QuickHotkeyInterviewActivationPayload>(
      "quick-hotkey-interview-activate",
      (event) => {
        const payload = event.payload;
        if (!payload?.recording_id || !payload?.qa_thread_id) {
          return;
        }

        const historyUi = useHistoryUiStore.getState();
        const accepted = historyUi.markQuickHotkeyActivation(
          payload.recording_id,
          payload.qa_thread_id,
        );

        if (!accepted) {
          return;
        }

        historyUi.setInterviewMode(false);
        historyUi.disarmActiveIncident("unknown");
        setCurrentSection("history");
      },
    );

    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    const unlistenPromise = listen("quick-hotkey-interview-deactivate", () => {
      const historyUi = useHistoryUiStore.getState();
      historyUi.setInterviewMode(false);
      historyUi.disarmActiveIncident("unknown");
    });

    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  const checkOnboardingStatus = async () => {
    try {
      let hasBluePartnerKey = false;
      let hasAgencyApiKey = false;
      let hasRequiredIdentity = false;

      try {
        const [providerSettings, appSettingsResult] = await Promise.all([
          getTtsProviderSettings(),
          commands.getAppSettings(),
        ]);

        hasBluePartnerKey = Boolean(
          providerSettings.external?.tokenApiKeyMasked?.trim(),
        );

        if (appSettingsResult.status === "ok") {
          const customApiKey =
            appSettingsResult.data.post_process_api_keys?.custom?.trim() ?? "";
          hasAgencyApiKey = customApiKey.length > 0;

          hasRequiredIdentity = [
            appSettingsResult.data.username,
            appSettingsResult.data.rank,
            appSettingsResult.data.agency,
            appSettingsResult.data.jurisdiction,
          ].every(
            (value) => typeof value === "string" && value.trim().length > 0,
          );
        }
      } catch (keyError) {
        console.warn("Failed to check TTS provider key state:", keyError);
      }

      const hasKeys = hasBluePartnerKey && hasAgencyApiKey;
      setHasRequiredApiKeys(hasKeys);

      if (!hasKeys) {
        setOnboardingStep("partnerKey");
        return;
      }

      if (platform() === "macos") {
        try {
          const [hasAccessibility, hasMicrophone] = await Promise.all([
            checkAccessibilityPermission(),
            checkMicrophonePermission(),
          ]);
          if (!hasAccessibility || !hasMicrophone) {
            setOnboardingStep("accessibility");
            return;
          }
        } catch (e) {
          console.warn("Failed to check permissions:", e);
        }
      }

      if (hasRequiredIdentity) {
        try {
          const modelsAvailable = await commands.hasAnyModelsAvailable();
          if (modelsAvailable.status === "ok" && modelsAvailable.data) {
            setBootRequiresProvisioning(false);
            setOnboardingStep("done");
            return;
          }
        } catch (modelCheckError) {
          console.warn(
            "Failed to check downloaded models status:",
            modelCheckError,
          );
        }
      }

      const bootStatus = await commands.modelBootStatus();
      if (bootStatus.status === "ok") {
        setBootRequiresProvisioning(bootStatus.data.requiresProvisioning);

        if (!hasRequiredIdentity || bootStatus.data.requiresProvisioning) {
          setOnboardingStep("boot");
          return;
        }
      }

      setOnboardingStep("done");
    } catch (error) {
      console.error("Failed to check onboarding status:", error);
      setOnboardingStep("accessibility");
    }
  };

  const handlePartnerKeyComplete = (apiKey: string) => {
    setOnboardingPartnerKey(apiKey);
    setHasRequiredApiKeys(true);
    checkOnboardingStatus().catch((error) => {
      console.error("Failed to refresh onboarding status:", error);
      setOnboardingStep("partnerKey");
    });
  };

  const handleAccessibilityComplete = () => {
    checkOnboardingStatus().catch((error) => {
      console.error("Failed to refresh onboarding status:", error);
      setOnboardingStep("accessibility");
    });
  };

  const handleReplayOnboarding = () => {
    hasCompletedPostOnboardingInit.current = false;
    setOnboardingPartnerKey(null);
    setHasRequiredApiKeys(false);
    setBootRequiresProvisioning(false);
    setOnboardingStep("partnerKey");
  };
  const handleAccessibilityBack = () => {
    setOnboardingStep("partnerKey");
  };

  const handleBootBack = () => {
    if (platform() === "macos") {
      setOnboardingStep("accessibility");
      return;
    }

    setOnboardingStep("partnerKey");
  };

  const handleBootOnboardingComplete = () => {
    setOnboardingStep("done");
    setCurrentSection("history");
  };

  const handleSectionChange = useCallback((section: SidebarSection) => {
    setCurrentSection(section);

    if (section === "passOns" || section === "archive") {
      window.dispatchEvent(
        new CustomEvent("history-list-reset-filter", {
          detail: { section },
        }),
      );
    }
  }, []);

  useEffect(() => {
    const handleReplayOnboardingRequest = () => {
      handleReplayOnboarding();
    };

    window.addEventListener(
      REPLAY_ONBOARDING_EVENT,
      handleReplayOnboardingRequest,
    );
    return () => {
      window.removeEventListener(
        REPLAY_ONBOARDING_EVENT,
        handleReplayOnboardingRequest,
      );
    };
  }, []);

  // Still checking onboarding status
  if (onboardingStep === null) {
    return null;
  }

  if (onboardingStep === "partnerKey") {
    return <PartnerKeyOnboarding onComplete={handlePartnerKeyComplete} />;
  }

  if (onboardingStep === "accessibility") {
    return (
      <AccessibilityOnboarding
        onComplete={handleAccessibilityComplete}
        onBack={hasRequiredApiKeys ? undefined : handleAccessibilityBack}
      />
    );
  }

  if (onboardingStep === "boot") {
    return (
      <BootGate
        apiKey={onboardingPartnerKey}
        requiresProvisioning={bootRequiresProvisioning}
        allowProvisioningSkip={false}
        onComplete={handleBootOnboardingComplete}
        onBack={
          platform() === "macos" || !hasRequiredApiKeys
            ? handleBootBack
            : undefined
        }
      />
    );
  }

  return (
    <div
      dir={direction}
      className="h-screen flex flex-col select-none cursor-default"
    >
      <Toaster
        theme="system"
        toastOptions={{
          unstyled: true,
          classNames: {
            toast:
              "bg-background border border-mid-gray/20 rounded-lg shadow-lg px-4 py-3 flex items-center gap-3 text-sm",
            title: "font-medium",
            description: "text-mid-gray",
          },
        }}
      />
      {/* Main content area that takes remaining space */}
      <div className="flex-1 flex overflow-hidden">
        <Sidebar
          activeSection={currentSection}
          onSectionChange={handleSectionChange}
        />
        {/* Scrollable content area */}
        <div className="flex-1 flex flex-col overflow-hidden">
          <div className="flex-1 overflow-y-auto">
            {isFullWidthSection ? (
              renderSettingsContent(currentSection, settings)
            ) : (
              <div className="flex flex-col items-center p-4 gap-4">
                <AccessibilityPermissions />
                {renderSettingsContent(currentSection, settings)}
              </div>
            )}
          </div>
        </div>
      </div>
      {/* Fixed footer at bottom */}
      <Footer />
    </div>
  );
}

export default App;
