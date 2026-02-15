import React from "react";
import { useTranslation } from "react-i18next";
import {
  FlaskConical,
  Info,
  Sparkles,
  Mic,
  Archive,
  Cog,
  FileText,
  Inbox,
  ScrollText,
} from "lucide-react";
import appIcon from "../assets/icon.png";
import { useSettings } from "../hooks/useSettings";
import { FEATURE_FLAGS } from "../lib/constants/featureFlags";
import {
  GeneralSettings,
  HistorySettings,
  ArchiveSettings,
  DebugSettings,
  AboutSettings,
  PostProcessingSettings,
} from "./settings";
import NotesView from "./notes/NotesView";
import InboxView from "./inbox/InboxView";
import { LogsView } from "./settings/debug/LogsView";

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
  archive: {
    labelKey: "sidebar.archive",
    icon: Archive,
    component: ArchiveSettings,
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
    enabled: (settings) => settings?.debug_mode ?? false,
  },
  debug: {
    labelKey: "sidebar.debug",
    icon: FlaskConical,
    component: DebugSettings,
    enabled: (settings) =>
      (settings?.debug_mode ?? false) &&
      (import.meta.env.DEV || FEATURE_FLAGS.debug),
  },
  logs: {
    labelKey: "sidebar.logs",
    icon: ScrollText,
    component: LogsView,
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
  const appName = t("sidebar.appName");

  const availableSections = Object.entries(SECTIONS_CONFIG)
    .filter(([_, config]) => config.enabled(settings))
    .map(([id, config]) => ({ id: id as SidebarSection, ...config }));

  return (
    <div className="flex flex-col h-full border-e items-center text-text/70 w-14 px-1 border-mid-gray/10">
      <div className="mt-3 mb-2 flex items-center justify-center w-9 h-9">
        <img
          src={appIcon}
          alt={appName}
          className="w-7 h-7"
        />
      </div>
      <div className="flex flex-col w-full items-center gap-1 pt-2 border-t border-mid-gray/10">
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
              className={`group relative flex items-center rounded-lg transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/40 w-10 h-10 justify-center ${
                isActive
                  ? "bg-mid-gray/10 text-text"
                  : "hover:bg-mid-gray/10 hover:text-text/90 text-text/70"
              }`}
            >
              <Icon width={24} height={24} className="shrink-0" />
              <span className="sr-only">{label}</span>
              <span className="pointer-events-none absolute left-full ml-2 whitespace-nowrap rounded-md bg-background/95 border border-mid-gray/30 px-2 py-1 text-xs font-medium text-text shadow-lg opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100 z-50">
                {label}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
};
