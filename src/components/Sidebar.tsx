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
    enabled: (settings) => settings?.debug_mode ?? false,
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

  const availableSections = Object.entries(SECTIONS_CONFIG)
    .filter(([_, config]) => config.enabled(settings))
    .map(([id, config]) => ({ id: id as SidebarSection, ...config }));

  return (
    <div className="flex flex-col w-32 h-full border-e border-mid-gray/15 items-center px-2 text-text/80">
      <div className="m-4 text-base font-semibold text-text/80">
        {t("sidebar.appName")}
      </div>
      <div className="flex flex-col w-full items-center gap-1 pt-2 border-t border-mid-gray/15">
        {availableSections.map((section) => {
          const Icon = section.icon;
          const isActive = activeSection === section.id;

          return (
            <div
              key={section.id}
              className={`flex gap-2 items-center p-2 w-full rounded-lg cursor-pointer transition-colors ${
                isActive
                  ? "bg-logo-primary/40 text-text"
                  : "hover:bg-mid-gray/10 hover:text-text/90 text-text/70"
              }`}
              onClick={() => onSectionChange(section.id)}
            >
              <Icon width={24} height={24} className="shrink-0" />
              <p
                className="text-sm font-medium truncate"
                title={t(section.labelKey)}
              >
                {t(section.labelKey)}
              </p>
            </div>
          );
        })}
      </div>
    </div>
  );
};
