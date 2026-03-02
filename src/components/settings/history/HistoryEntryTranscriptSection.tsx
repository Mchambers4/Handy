import React from "react";
import { useTranslation } from "react-i18next";
import { AudioPlayer } from "../../ui/AudioPlayer";

interface HistoryEntryTranscriptSectionProps {
  displayTranscriptText: string;
  onLoadAudio: () => Promise<string | null>;
}

export const HistoryEntryTranscriptSection: React.FC<
  HistoryEntryTranscriptSectionProps
> = ({ displayTranscriptText, onLoadAudio }) => {
  const { t } = useTranslation();

  return (
    <section className="space-y-2 border-t border-mid-gray/20 pt-4">
      <div className="text-[11px] font-semibold tracking-[0.2em] text-text/50">
        {t("settings.history.transcriptLabel")}
      </div>
      <p className="recordings-transcript text-text/90 text-sm whitespace-pre-wrap select-text cursor-text">
        {displayTranscriptText.length > 0 ? displayTranscriptText : "--"}
      </p>
      <div className="pt-2">
        <AudioPlayer onLoadRequest={onLoadAudio} className="w-full" />
      </div>
    </section>
  );
};
