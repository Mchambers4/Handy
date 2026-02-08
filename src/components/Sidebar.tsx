import React from "react";
import { useTranslation } from "react-i18next";
import {
  FlaskConical,
  Info,
  Sparkles,
  Mic,
  Cog,
  FileText,
  Inbox,
} from "lucide-react";
import { useSettings } from "../hooks/useSettings";
import { FEATURE_FLAGS } from "../lib/constants/featureFlags";
import {
  GeneralSettings,
  HistorySettings,
  DebugSettings,
  AboutSettings,
  PostProcessingSettings,
} from "./settings";
import NotesView from "./notes/NotesView";
import InboxView from "./inbox/InboxView";

export type SidebarSection = keyof typeof SECTIONS_CONFIG;

interface IconProps {
  width?: number | string;
  height?: number | string;
  size?: number | string;
  className?: string;
  [key: string]: any;
}

interface SectionConfig {
  labelKey: string;
  icon: React.ComponentType<IconProps>;
  component: React.ComponentType;
  enabled: (settings: any) => boolean;
}

export const SECTIONS_CONFIG = {
  notes: {
    labelKey: "sidebar.notes",
    icon: FileText,
    component: NotesView,
    enabled: () => FEATURE_FLAGS.notes,
  },
  inbox: {
    labelKey: "sidebar.inbox",
    icon: Inbox,
    component: InboxView,
    enabled: () => FEATURE_FLAGS.inbox,
  },
  history: {
    labelKey: "sidebar.history",
    icon: Mic,
    component: HistorySettings,
    enabled: () => true,
  },
  general: {
    labelKey: "sidebar.general",
    icon: Cog,
    component: GeneralSettings,
    enabled: () => true,
  },
  postprocessing: {
    labelKey: "sidebar.postProcessing",
    icon: Sparkles,
    component: PostProcessingSettings,
    enabled: (settings) => settings?.post_process_enabled ?? false,
  },
  debug: {
    labelKey: "sidebar.debug",
    icon: FlaskConical,
    component: DebugSettings,
    enabled: (settings) =>
      (settings?.debug_mode ?? false) &&
      (import.meta.env.DEV || FEATURE_FLAGS.debug),
  },
  about: {
    labelKey: "sidebar.about",
    icon: Info,
    component: AboutSettings,
    enabled: () => false,
  },
} as const satisfies Record<string, SectionConfig>;

interface SidebarProps {
  activeSection: SidebarSection;
  onSectionChange: (section: SidebarSection) => void;
}

export const Sidebar: React.FC<SidebarProps> = ({
  activeSection,
  onSectionChange,
}) => {
  const { t } = useTranslation();
  const { settings } = useSettings();
  const isCompact = activeSection === "history";
  const appName = t("sidebar.appName");
  const appInitial = appName?.trim()?.[0] ?? "H";

  const availableSections = Object.entries(SECTIONS_CONFIG)
    .filter(([_, config]) => config.enabled(settings))
    .map(([id, config]) => ({ id: id as SidebarSection, ...config }));

  return (
    <div
      className={`flex flex-col h-full border-e items-center text-text/70 ${
        isCompact
          ? "w-14 px-1 border-mid-gray/10"
          : "w-32 px-2 border-mid-gray/15"
      }`}
    >
      {isCompact ? (
        <div className="mt-3 mb-2 flex items-center justify-center w-9 h-9 rounded-full border border-mid-gray/20 text-xs font-semibold text-text/60">
          {appInitial}
        </div>
      ) : (
        <div className="m-4 text-base font-semibold text-text/80">
          {appName}
        </div>
      )}
      <div
        className={`flex flex-col w-full items-center gap-1 pt-2 ${
          isCompact ? "border-t border-mid-gray/10" : "border-t border-mid-gray/15"
        }`}
      >
        {availableSections.map((section) => {
          const Icon = section.icon;
          const isActive = activeSection === section.id;
          const label = t(section.labelKey);

          return (
            <button
              key={section.id}
              type="button"
              aria-label={label}
              onClick={() => onSectionChange(section.id)}
              className={`group relative flex items-center rounded-lg transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/40 ${
                isCompact
                  ? "w-10 h-10 justify-center"
                  : "w-full gap-2 px-2 py-2"
              } ${
                isActive
                  ? isCompact
                    ? "bg-mid-gray/10 text-text"
                    : "bg-logo-primary/40 text-text"
                  : "hover:bg-mid-gray/10 hover:text-text/90 text-text/70"
              }`}
            >
              <Icon width={24} height={24} className="shrink-0" />
              {isCompact ? (
                <>
                  <span className="sr-only">{label}</span>
                  <span className="pointer-events-none absolute left-full ml-2 whitespace-nowrap rounded-md bg-text/90 px-2 py-1 text-xs font-medium text-background opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100">
                    {label}
                  </span>
                </>
              ) : (
                <p className="text-sm font-medium truncate" title={label}>
                  {label}
                </p>
              )}
            </button>
          );
        })}
      </div>
    </div>
  );
};
