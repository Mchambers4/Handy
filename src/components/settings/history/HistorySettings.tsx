import React, {
  useState,
  useEffect,
  useCallback,
  useRef,
  useMemo,
} from "react";
import { useTranslation } from "react-i18next";
import { AudioPlayer } from "../../ui/AudioPlayer";
import { Button } from "../../ui/Button";
import { Copy, Check, Trash2, FolderOpen } from "lucide-react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { readFile } from "@tauri-apps/plugin-fs";
import { commands, type HistoryEntry } from "@/bindings";
import { formatDateTime } from "@/utils/dateFormat";
import { useOsType } from "@/hooks/useOsType";
import { getHeroEntry, groupRecordings } from "./recordingsQueue";

interface OpenRecordingsButtonProps {
  onClick: () => void;
  label: string;
}

const OpenRecordingsButton: React.FC<OpenRecordingsButtonProps> = ({
  onClick,
  label,
}) => (
  <Button
    onClick={onClick}
    variant="secondary"
    size="sm"
    className="flex items-center gap-2"
    title={label}
  >
    <FolderOpen className="w-4 h-4" />
    <span>{label}</span>
  </Button>
);

export const HistorySettings: React.FC = () => {
  const { t } = useTranslation();
  const osType = useOsType();
  const needsAttentionLabel = "Needs attention";
  const readyForReviewLabel = "Ready for review";
  const earlierLabel = "Earlier";
  const [historyEntries, setHistoryEntries] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [isHeroRecording, setIsHeroRecording] = useState(false);
  const [heroRecordError, setHeroRecordError] = useState<string | null>(null);

  const nextQuestionEntry = useMemo(
    () => getHeroEntry(historyEntries),
    [historyEntries],
  );

  const queueGroups = useMemo(
    () => groupRecordings(historyEntries),
    [historyEntries],
  );

  const loadHistoryEntries = useCallback(async () => {
    try {
      const result = await commands.getHistoryEntries();
      if (result.status === "ok") {
        setHistoryEntries(result.data);
      }
    } catch (error) {
      console.error("Failed to load history entries:", error);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadHistoryEntries();

    // Listen for history update events
    const setupListeners = async () => {
      const unlistenHistory = await listen("history-updated", () => {
        console.log("History updated, reloading entries...");
        loadHistoryEntries();
      });

      const unlistenSync = await listen("history-sync-updated", () => {
        console.log("History sync status updated, reloading entries...");
        loadHistoryEntries();
      });

      // Return cleanup function
      return () => {
        unlistenHistory();
        unlistenSync();
      };
    };

    let cleanupPromise = setupListeners();

    return () => {
      cleanupPromise.then((cleanup) => {
        if (cleanup) {
          cleanup();
        }
      });
    };
  }, [loadHistoryEntries]);

  const copyToClipboard = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
    } catch (error) {
      console.error("Failed to copy to clipboard:", error);
    }
  };

  const getAudioUrl = useCallback(
    async (fileName: string) => {
      try {
        const result = await commands.getAudioFilePath(fileName);
        if (result.status === "ok") {
          if (osType === "linux") {
            const fileData = await readFile(result.data);
            const blob = new Blob([fileData], { type: "audio/wav" });

            return URL.createObjectURL(blob);
          }

          return convertFileSrc(result.data, "asset");
        }
        return null;
      } catch (error) {
        console.error("Failed to get audio file path:", error);
        return null;
      }
    },
    [osType],
  );

  const deleteAudioEntry = async (id: number) => {
    try {
      await commands.deleteHistoryEntry(id);
    } catch (error) {
      console.error("Failed to delete audio entry:", error);
      throw error;
    }
  };

  const openRecordingsFolder = async () => {
    try {
      await commands.openRecordingsFolder();
    } catch (error) {
      console.error("Failed to open recordings folder:", error);
    }
  };

  const handleAnswerNextQuestion = () => {
    if (!nextQuestionEntry?.qa_thread_id) {
      return;
    }
    const threadId = nextQuestionEntry.qa_thread_id;
    commands
      .startQaAnswerRecording(threadId)
      .then((result) => {
        if (result.status === "ok") {
          setIsHeroRecording(result.data.recording);
          setHeroRecordError(null);
        } else {
          setHeroRecordError(result.error ?? "Failed to start recording");
        }
      })
      .catch((error) => {
        console.error("Failed to start recording:", error);
        setHeroRecordError("Failed to start recording");
      });
  };

  if (loading) {
    return (
      <div className="max-w-3xl w-full mx-auto space-y-6">
        <div className="space-y-2">
          <div className="px-4 flex items-center justify-between">
            <div>
              <h2 className="text-xs font-medium text-mid-gray uppercase tracking-wide">
                {t("settings.history.title")}
              </h2>
            </div>
            <OpenRecordingsButton
              onClick={openRecordingsFolder}
              label={t("settings.history.openFolder")}
            />
          </div>
          <div className="bg-background border border-mid-gray/20 rounded-lg overflow-visible">
            <div className="px-4 py-3 text-center text-text/60">
              {t("settings.history.loading")}
            </div>
          </div>
        </div>
      </div>
    );
  }

  if (historyEntries.length === 0) {
    return (
      <div className="max-w-3xl w-full mx-auto space-y-6">
        <div className="space-y-2">
          <div className="px-4 flex items-center justify-between">
            <div>
              <h2 className="text-xs font-medium text-mid-gray uppercase tracking-wide">
                {t("settings.history.title")}
              </h2>
            </div>
            <OpenRecordingsButton
              onClick={openRecordingsFolder}
              label={t("settings.history.openFolder")}
            />
          </div>
          <div className="bg-background border border-mid-gray/20 rounded-lg overflow-visible">
            <div className="px-4 py-3 text-center text-text/60">
              {t("settings.history.empty")}
            </div>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="max-w-3xl w-full mx-auto space-y-6">
      <div className="space-y-2">
        <div className="px-4 flex items-center justify-between">
          <div>
            <h2 className="text-xs font-medium text-mid-gray uppercase tracking-wide">
              {t("settings.history.title")}
            </h2>
          </div>
          <OpenRecordingsButton
            onClick={openRecordingsFolder}
            label={t("settings.history.openFolder")}
          />
        </div>
        {nextQuestionEntry ? (
          <div className="recordings-hero rounded-2xl border border-mid-gray/30 bg-background p-6 shadow-md">
            <div className="text-[11px] font-semibold tracking-[0.2em] text-mid-gray">
              {t("settings.history.nextQuestionLabel")}
            </div>
            <div className="mt-2 text-base text-text/90 whitespace-pre-wrap">
              {nextQuestionEntry.qa_current_question}
            </div>
            <div className="mt-4">
              <Button onClick={handleAnswerNextQuestion}>
                {isHeroRecording
                  ? t("inbox.recording")
                  : t("settings.history.answerQuestion")}
              </Button>
            </div>
            {heroRecordError ? (
              <div className="pt-3 text-xs text-red-300">{heroRecordError}</div>
            ) : null}
          </div>
        ) : null}
        <div className="space-y-6">
          {queueGroups.needsAttention.length > 0 ? (
            <div className="recordings-queue-group space-y-3">
              <div className="recordings-queue-header px-1 text-[11px] font-semibold tracking-[0.2em] text-mid-gray uppercase">
                {needsAttentionLabel}
              </div>
              <div className="space-y-4">
                {queueGroups.needsAttention.map((entry) => (
                  <HistoryEntryComponent
                    key={entry.id}
                    entry={entry}
                    onCopyText={() => copyToClipboard(entry.transcription_text)}
                    onCopyContent={copyToClipboard}
                    getAudioUrl={getAudioUrl}
                    deleteAudio={deleteAudioEntry}
                  />
                ))}
              </div>
            </div>
          ) : null}
          {queueGroups.readyForReview.length > 0 ? (
            <div className="recordings-queue-group space-y-3">
              <div className="recordings-queue-header px-1 text-[11px] font-semibold tracking-[0.2em] text-mid-gray uppercase">
                {readyForReviewLabel}
              </div>
              <div className="space-y-4">
                {queueGroups.readyForReview.map((entry) => (
                  <HistoryEntryComponent
                    key={entry.id}
                    entry={entry}
                    onCopyText={() => copyToClipboard(entry.transcription_text)}
                    onCopyContent={copyToClipboard}
                    getAudioUrl={getAudioUrl}
                    deleteAudio={deleteAudioEntry}
                  />
                ))}
              </div>
            </div>
          ) : null}
          {queueGroups.archived.length > 0 ? (
            <div className="recordings-queue-group space-y-3">
              <div className="recordings-queue-header px-1 text-[11px] font-semibold tracking-[0.2em] text-mid-gray uppercase">
                {earlierLabel}
              </div>
              <div className="space-y-4">
                {queueGroups.archived.map((entry) => (
                  <HistoryEntryComponent
                    key={entry.id}
                    entry={entry}
                    onCopyText={() => copyToClipboard(entry.transcription_text)}
                    onCopyContent={copyToClipboard}
                    getAudioUrl={getAudioUrl}
                    deleteAudio={deleteAudioEntry}
                  />
                ))}
              </div>
            </div>
          ) : null}
        </div>
      </div>
    </div>
  );
};

interface HistoryEntryProps {
  entry: HistoryEntry;
  onCopyText: () => void;
  onCopyContent: (text: string) => void;
  getAudioUrl: (fileName: string) => Promise<string | null>;
  deleteAudio: (id: number) => Promise<void>;
}

const HistoryEntryComponent: React.FC<HistoryEntryProps> = ({
  entry,
  onCopyText,
  onCopyContent,
  getAudioUrl,
  deleteAudio,
}) => {
  const { t, i18n } = useTranslation();
  const [showCopied, setShowCopied] = useState(false);
  const [copyIndicator, setCopyIndicator] = useState<"narrative" | "report" | null>(
    null,
  );
  const [isDeleteArmed, setIsDeleteArmed] = useState(false);
  const deleteArmTimer = useRef<number | null>(null);
  const notAnsweredLabel = "Not yet answered.";
  const emptyNarrativeLabel = "No narrative yet";

  const handleLoadAudio = useCallback(
    () => getAudioUrl(entry.file_name),
    [getAudioUrl, entry.file_name],
  );

  const handleCopyText = () => {
    onCopyText();
    setShowCopied(true);
    setTimeout(() => setShowCopied(false), 2000);
  };

  const handleDeleteEntry = async () => {
    if (!isDeleteArmed) {
      setIsDeleteArmed(true);
      if (deleteArmTimer.current) {
        window.clearTimeout(deleteArmTimer.current);
      }
      deleteArmTimer.current = window.setTimeout(() => {
        setIsDeleteArmed(false);
        deleteArmTimer.current = null;
      }, 2500);
      return;
    }

    try {
      await deleteAudio(entry.id);
      setIsDeleteArmed(false);
    } catch (error) {
      console.error("Failed to delete entry:", error);
      alert(t("settings.history.deleteError"));
    }
  };

  const formattedDate = formatDateTime(String(entry.timestamp), i18n.language);
  const needsAttention = Boolean(
    entry.qa_current_question && entry.qa_thread_id,
  );
  const entryStateLabel = needsAttention ? "Needs attention" : "Ready for review";

  // Sync status indicator colors
  const getSyncStatusColor = () => {
    switch (entry.sync_status) {
      case "synced":
        return "bg-green-500";
      case "failed":
        return "bg-red-500";
      case "pending":
      default:
        return "bg-gray-400";
    }
  };

  const getSyncStatusTitle = () => {
    switch (entry.sync_status) {
      case "synced":
        return t("settings.history.syncStatus.synced", "Synced");
      case "failed":
        return t("settings.history.syncStatus.failed", "Sync failed");
      case "pending":
      default:
        return t("settings.history.syncStatus.pending", "Pending sync");
    }
  };

  const getAiStatusColor = () => {
    switch (entry.qa_status) {
      case "error":
        return "bg-red-500";
      case "draft_ready":
      case "needs_answer":
      case "ready_for_final":
        return "bg-green-500";
      case "captured":
        return "bg-yellow-400";
      default:
        return "bg-gray-400";
    }
  };

  const getAiStatusTitle = () => {
    switch (entry.qa_status) {
      case "error":
        return entry.qa_last_error
          ? t("settings.history.aiStatus.errorDetail", {
              error: entry.qa_last_error,
            })
          : t("settings.history.aiStatus.error");
      case "draft_ready":
      case "needs_answer":
      case "ready_for_final":
        return t("settings.history.aiStatus.ready");
      case "captured":
        return t("settings.history.aiStatus.thinking");
      default:
        return t("settings.history.aiStatus.idle");
    }
  };

  const showAiError = entry.qa_status === "error" && entry.qa_last_error;

  const qaBlockPattern = /---\s*Q:\s*([\s\S]*?)\s*A:\s*([\s\S]*?)\s*---/g;
  const qaPairs = useMemo(() => {
    const pairs: Array<{ question: string; answer: string | null }> = [];
    const regex = new RegExp(qaBlockPattern);
    let match = regex.exec(entry.transcription_text);
    while (match) {
      pairs.push({
        question: match[1].trim(),
        answer: match[2].trim(),
      });
      match = regex.exec(entry.transcription_text);
    }
    return pairs;
  }, [entry.transcription_text]);

  const transcriptText = useMemo(() => {
    if (qaPairs.length === 0) {
      return entry.transcription_text.trim();
    }
    return entry.transcription_text
      .replace(new RegExp(qaBlockPattern), "")
      .replace(/\n{3,}/g, "\n\n")
      .trim();
  }, [entry.transcription_text, qaPairs.length]);

  const qaItems = useMemo(() => {
    const items = [...qaPairs];
    if (entry.qa_current_question) {
      const exists = items.some(
        (item) => item.question === entry.qa_current_question,
      );
      if (!exists) {
        items.push({ question: entry.qa_current_question, answer: null });
      }
    }
    return items;
  }, [qaPairs, entry.qa_current_question]);

  const draftNarrativeText = (entry.draft_narrative ?? "").trim();
  const hasDraftNarrative = draftNarrativeText.length > 0;

  const handleCopyNarrative = () => {
    if (!hasDraftNarrative) {
      return;
    }
    onCopyContent(draftNarrativeText);
    setCopyIndicator("narrative");
    setTimeout(() => setCopyIndicator(null), 2000);
  };

  const handleCopyFullReport = () => {
    if (!hasDraftNarrative) {
      return;
    }
    const sections: string[] = [];
    if (transcriptText.length > 0) {
      sections.push(`TRANSCRIPT\n${transcriptText}`);
    }
    if (qaItems.length > 0) {
      const qaText = qaItems
        .map((item) => {
          const answer =
            item.answer && item.answer.length > 0 ? item.answer : notAnsweredLabel;
          return `Q: ${item.question}\nA: ${answer}`;
        })
        .join("\n\n");
      sections.push(`FOLLOW-UP Q&A\n${qaText}`);
    }
    sections.push(`DRAFT NARRATIVE\n${draftNarrativeText}`);

    onCopyContent(sections.join("\n\n"));
    setCopyIndicator("report");
    setTimeout(() => setCopyIndicator(null), 2000);
  };

  useEffect(() => {
    return () => {
      if (deleteArmTimer.current) {
        window.clearTimeout(deleteArmTimer.current);
      }
    };
  }, []);

  return (
    <div className="bg-background border border-mid-gray/20 rounded-lg overflow-hidden px-5 py-4 flex flex-col gap-4">
      <div className="flex justify-between items-center">
        <div className="flex items-center gap-2">
          <div
            className={`w-2 h-2 rounded-full ${getSyncStatusColor()}`}
            title={getSyncStatusTitle()}
          />
          <div
            className={`w-2 h-2 rounded-full ${getAiStatusColor()}`}
            title={getAiStatusTitle()}
          />
          <p className="text-sm font-medium">{formattedDate}</p>
          <span className="text-[11px] font-semibold tracking-[0.18em] uppercase text-mid-gray">
            {entryStateLabel}
          </span>
        </div>
        <div className="flex items-center gap-1">
          <button
            onClick={handleCopyText}
            className="text-text/50 hover:text-logo-primary  hover:border-logo-primary transition-colors cursor-pointer"
            title={t("settings.history.copyToClipboard")}
          >
            {showCopied ? (
              <Check width={16} height={16} />
            ) : (
              <Copy width={16} height={16} />
            )}
          </button>
          <button
            onClick={handleDeleteEntry}
            className={`transition-colors cursor-pointer ${
              isDeleteArmed
                ? "text-red-400 hover:text-red-300"
                : "text-text/50 hover:text-text/70"
            }`}
            title={t("settings.history.delete")}
          >
            <Trash2 width={16} height={16} />
          </button>
        </div>
      </div>
      <div className="space-y-5">
        <section className="space-y-2">
          <div className="text-[11px] font-semibold tracking-[0.2em] text-mid-gray">
            {t("settings.history.transcriptLabel")}
          </div>
          <p className="text-text/90 text-sm whitespace-pre-wrap select-text cursor-text">
            {transcriptText.length > 0 ? transcriptText : "--"}
          </p>
        </section>

        {qaItems.length > 0 ? (
          <section className="space-y-3 border-t border-mid-gray/20 pt-4">
            <div className="text-[11px] font-semibold tracking-[0.2em] text-mid-gray">
              {t("settings.history.followUpLabel")}
            </div>
            <div className="space-y-3">
              {qaItems.map((item, index) => (
                <div
                  key={`${item.question}-${index}`}
                  className="rounded-md border border-mid-gray/20 bg-mid-gray/5 p-3 space-y-1"
                >
                  <div className="text-sm text-text/90">
                    <span className="text-mid-gray">
                      {t("settings.history.questionPrefix")}
                    </span>{" "}
                    {item.question}
                  </div>
                  <div className="text-sm text-text/80">
                    <span className="text-mid-gray">
                      {t("settings.history.answerPrefix")}
                    </span>{" "}
                    {item.answer && item.answer.length > 0
                      ? item.answer
                      : notAnsweredLabel}
                  </div>
                </div>
              ))}
            </div>
            {showAiError ? (
              <div className="rounded-md border border-red-500/40 bg-red-500/10 p-3 text-xs text-red-200">
                {entry.qa_last_error}
              </div>
            ) : null}
          </section>
        ) : null}

        <section className="space-y-3 border-t border-mid-gray/20 pt-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="text-[11px] font-semibold tracking-[0.2em] text-mid-gray">
              {t("settings.history.draftNarrativeLabel")}
            </div>
            {hasDraftNarrative ? (
              <div className="flex flex-wrap gap-2">
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={handleCopyNarrative}
                >
                  {t("settings.history.copyNarrative")}
                  {copyIndicator === "narrative" ? (
                    <Check width={14} height={14} className="ml-2" />
                  ) : null}
                </Button>
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={handleCopyFullReport}
                >
                  {t("settings.history.copyFullReport")}
                  {copyIndicator === "report" ? (
                    <Check width={14} height={14} className="ml-2" />
                  ) : null}
                </Button>
              </div>
            ) : null}
          </div>
          <p className="text-text/90 text-sm whitespace-pre-wrap select-text cursor-text">
            {hasDraftNarrative ? draftNarrativeText : emptyNarrativeLabel}
          </p>
        </section>
      </div>
      <div className="border-t border-mid-gray/20 pt-3">
        <AudioPlayer onLoadRequest={handleLoadAudio} className="w-full" />
      </div>
    </div>
  );
};
