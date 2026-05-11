import React, { useState } from "react";
import { ChevronRight } from "lucide-react";
import { SettingsGroup } from "../../ui/SettingsGroup";

interface CollapsibleSettingsSectionProps {
  title: string;
  children: React.ReactNode;
  defaultExpanded?: boolean;
}

export const CollapsibleSettingsSection: React.FC<
  CollapsibleSettingsSectionProps
> = ({ title, children, defaultExpanded = false }) => {
  const [isExpanded, setIsExpanded] = useState(defaultExpanded);

  return (
    <div className="space-y-2">
      <button
        type="button"
        onClick={() => setIsExpanded((expanded) => !expanded)}
        className="px-4 w-full flex items-center gap-2 text-xs font-medium text-mid-gray uppercase tracking-wide text-left hover:text-logo-primary transition-colors"
      >
        <ChevronRight
          className={`h-4 w-4 transition-transform duration-150 ${isExpanded ? "rotate-90" : "rotate-0"}`}
          aria-hidden="true"
        />
        <span>{title}</span>
      </button>
      {isExpanded ? <SettingsGroup>{children}</SettingsGroup> : null}
    </div>
  );
};
