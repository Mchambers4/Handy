import React, {
  useState,
  useEffect,
  useCallback,
  useRef,
  useMemo,
  useImperativeHandle,
} from "react";
import { useTranslation } from "react-i18next";
import { AudioPlayer } from "../../ui/AudioPlayer";
import { Button } from "../../ui/Button";
import { ChevronRight, ChevronUp } from "lucide-react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { readFile } from "@tauri-apps/plugin-fs";
import { toast } from "sonner";
import {
  commands,
  type HistoryEntry,
  type PassOnStatus,
  type QaThreadDetail,
  type ReportVersionSummary,
} from "@/bindings";
import { formatDateTime } from "@/utils/dateFormat";
import { useOsType } from "@/hooks/useOsType";
import { useSettings } from "@/hooks/useSettings";
import { useAppendArmingSafety } from "@/hooks/useAppendArmingSafety";
import { useReportVersions } from "@/hooks/useReportVersions";
import { useHistoryUiStore } from "@/stores/historyUiStore";
import { groupRecordings } from "./recordingsQueue";
import { HistoryHeroSection } from "./HistoryHeroSection";
import { HistoryEntryFollowUpPanel } from "./HistoryEntryFollowUpPanel";
import { HistoryEntryReportPanel } from "./HistoryEntryReportPanel";
import { HistoryEntryComponent as HistoryEntryComponentImpl } from "./HistoryEntryComponent";
import { HistoryQueueGroupSection } from "./HistoryQueueGroupSection";
import {
  HISTORY_QUEUE_GROUP_ORDER,
  getHistoryQueueGroupLabel,
} from "./historyQueueGroupConfig";
import {
  isEntryQuestionArmActive,
  type HistoryEntryRenderProps,
} from "./historyEntryRenderProps";
import type { HistoryQueueGroupLabels } from "./historyViewTypes";

export interface HistoryEntryActionsHandle {
  copyNarrative: () => void;
  copyFullReport: () => void;
  regenerateNarrative: () => void;
  regenerateQuestions: () => void;
  deleteEntry: () => boolean;
  getDeleteArmed: () => boolean;
}

type HistoryEntryWithCleanup = HistoryEntry & {
  transcript_clean?: string | null;
  transcript_json?: string | null;
};

export const HistorySettings: React.FC = () => {
  const { t, i18n } = useTranslation();
  const { settings } = useSettings();
  const osType = useOsType();
  const needsAttentionLabel = "Needs attention";
  const analyzingLabel = "";
  const readyForReviewLabel = "";
  const earlierLabel = "Earlier";
  const queueGroupLabels = useMemo<HistoryQueueGroupLabels>(
    () => ({
      needsAttention: needsAttentionLabel,
      analyzing: analyzingLabel,
      readyForReview: readyForReviewLabel,
      archived: earlierLabel,
    }),
    [analyzingLabel, earlierLabel, needsAttentionLabel, readyForReviewLabel],
  );
  const moreMenuButtonIcon = "\u22ef";
  const [historyEntries, setHistoryEntries] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [isHeroArmed, setIsHeroArmed] = useState(false);
  const [armedThreadId, setArmedThreadId] = useState<string | null>(null);
  const [heroRecordError, setHeroRecordError] = useState<string | null>(null);
  const [copyIndicator, setCopyIndicator] = useState<
    "narrative" | "report" | null
  >(null);
  const [isMoreMenuOpen, setIsMoreMenuOpen] = useState(false);
  const [moreMenuIndex, setMoreMenuIndex] = useState(0);
  const [isHeroDeleteArmed, setIsHeroDeleteArmed] = useState(false);
  const [isRecordingActive, setIsRecordingActive] = useState(false);
  const [heroTypedAnswer, setHeroTypedAnswer] = useState("");
  const [isSubmittingHeroTypedAnswer, setIsSubmittingHeroTypedAnswer] =
    useState(false);
  const [heroTypedAnswerError, setHeroTypedAnswerError] = useState<
    string | null
  >(null);
  const [qaThreadDetails, setQaThreadDetails] = useState<
    Record<string, QaThreadDetail>
  >({});
  const containerRef = useRef<HTMLDivElement | null>(null);
  const activeEntryActionsRef = useRef<HistoryEntryActionsHandle | null>(null);
  const moreMenuButtonRef = useRef<HTMLButtonElement | null>(null);
  const moreMenuRef = useRef<HTMLDivElement | null>(null);
  const moreMenuItemRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const previousActiveRecordingId = useRef<number | null>(null);
  const previousIsRecordingActiveRef = useRef(false);
  const isHeroArmedRef = useRef(false);
  const armedThreadIdRef = useRef<string | null>(null);
  const isInterviewModeRef = useRef(false);
  const historyEntriesRef = useRef<HistoryEntry[]>([]);
  const lastAutoArmedThreadIdRef = useRef<string | null>(null);
  const {
    activeRecordingId,
    isInterviewMode,
    lastActivatedAt,
    armActiveIncident,
    disarmActiveIncident,
    refreshArmTtl,
    seedLastActivatedAt,
    setLastActivatedAtFromEntries,
    setInterviewMode,
  } = useHistoryUiStore();

  useAppendArmingSafety();

  const clearHeroArmUiOnly = useCallback(() => {
    setIsHeroArmed(false);
    setArmedThreadId(null);
    setHeroRecordError(null);
  }, []);

  useEffect(() => {
    historyEntriesRef.current = historyEntries;
  }, [historyEntries]);

  const selectedEntry = useMemo(() => {
    if (activeRecordingId === null) {
      return null;
    }
    return (
      historyEntries.find((entry) => entry.id === activeRecordingId) ?? null
    );
  }, [activeRecordingId, historyEntries]);

  const activeThreadId = selectedEntry?.qa_thread_id ?? null;
  const activeThreadDetail = activeThreadId
    ? qaThreadDetails[activeThreadId]
    : undefined;

  const sortedHistoryEntries = useMemo(() => {
    const entries = [...historyEntries];

    // Sort by: active pinned, activation desc, created desc, id asc.
    entries.sort((a, b) => {
      const isActiveA = activeRecordingId === a.id;
      const isActiveB = activeRecordingId === b.id;
      if (isActiveA !== isActiveB) {
        return isActiveA ? -1 : 1;
      }

      const createdA = a.timestamp;
      const createdB = b.timestamp;
      const activationA = lastActivatedAt[a.id] ?? createdA;
      const activationB = lastActivatedAt[b.id] ?? createdB;
      if (activationA !== activationB) {
        return activationB - activationA;
      }
      if (createdA !== createdB) {
        return createdB - createdA;
      }
      return String(a.id).localeCompare(String(b.id));
    });

    return entries;
  }, [activeRecordingId, historyEntries, lastActivatedAt]);

  const activeEntry = selectedEntry;

  const sortedHistoryEntriesExcludingActive = useMemo(() => {
    if (activeRecordingId === null) {
      return sortedHistoryEntries;
    }
    return sortedHistoryEntries.filter(
      (entry) => entry.id !== activeRecordingId,
    );
  }, [activeRecordingId, sortedHistoryEntries]);

  const queueGroups = useMemo(
    () =>
      groupRecordings(
        sortedHistoryEntriesExcludingActive,
        settings?.auto_ai_pipeline_enabled ?? true,
        qaThreadDetails,
      ),
    [
      sortedHistoryEntriesExcludingActive,
      settings?.auto_ai_pipeline_enabled,
      qaThreadDetails,
    ],
  );

  const needsAttentionCount = queueGroups.needsAttention.length;

  const readyHeroEntry = useMemo(() => {
    if (queueGroups.readyForReview.length === 0) {
      return null;
    }
    return queueGroups.readyForReview.reduce((oldest, entry) =>
      entry.timestamp < oldest.timestamp ? entry : oldest,
    );
  }, [queueGroups.readyForReview]);

  const heroQuestionEntry =
    isInterviewMode && selectedEntry?.qa_thread_id ? selectedEntry : null;

  const heroReadyEntry = selectedEntry ? null : readyHeroEntry;

  const followUpAvailableCount = useMemo(() => {
    if (!selectedEntry?.qa_thread_id) {
      return 0;
    }

    if (activeThreadDetail?.pending_questions?.length) {
      const unanswered = activeThreadDetail.pending_questions.filter(
        (pending) => pending.status !== "answered",
      );
      const currentQuestionCount = activeThreadDetail.current_question ? 1 : 0;
      return Math.max(unanswered.length, currentQuestionCount);
    }

    if (
      selectedEntry.qa_current_question ||
      selectedEntry.qa_status === "needs_answer"
    ) {
      return 1;
    }

    return 0;
  }, [activeThreadDetail, selectedEntry]);

  const activeIncidentLabel = useMemo(() => {
    if (!selectedEntry) {
      return null;
    }

    const entryTitle = selectedEntry.title?.trim();
    if (entryTitle) {
      return entryTitle;
    }

    const formattedDate = formatDateTime(
      String(selectedEntry.timestamp),
      i18n.language,
    );
    return formattedDate;
  }, [i18n.language, selectedEntry]);

  const orderedPendingQuestions = useMemo(() => {
    if (!activeThreadDetail?.pending_questions?.length) {
      return [];
    }
    return [...activeThreadDetail.pending_questions].sort(
      (a, b) => a.order_index - b.order_index,
    );
  }, [activeThreadDetail?.pending_questions]);

  const currentQuestionText =
    heroQuestionEntry?.qa_current_question ??
    activeThreadDetail?.current_question ??
    null;
  const currentQuestionIndex = currentQuestionText
    ? orderedPendingQuestions.findIndex(
        (pending) => pending.question === currentQuestionText,
      )
    : -1;
  const totalQuestionCount = orderedPendingQuestions.length;
  const questionNumber =
    currentQuestionIndex >= 0
      ? currentQuestionIndex + 1
      : totalQuestionCount > 0
        ? 1
        : null;

  useEffect(() => {
    if (!activeThreadId) {
      invoke("clear_active_thread").catch((error) => {
        console.error("Failed to clear active thread:", error);
      });
      return;
    }

    invoke("set_active_thread", { threadId: activeThreadId }).catch((error) => {
      console.error("Failed to set active thread:", error);
    });

    return () => {
      invoke("clear_active_thread").catch((error) => {
        console.error("Failed to clear active thread:", error);
      });
    };
  }, [activeThreadId]);

  useEffect(() => {
    const entriesWithThreads = historyEntries.filter(
      (entry) => entry.qa_thread_id,
    );
    if (entriesWithThreads.length === 0) {
      return;
    }

    const missingThreadIds = entriesWithThreads
      .map((entry) => entry.qa_thread_id as string)
      .filter((threadId) => !qaThreadDetails[threadId]);

    if (missingThreadIds.length === 0) {
      return;
    }

    let isDisposed = false;

    const loadMissingThreads = async () => {
      const uniqueMissingThreadIds = Array.from(new Set(missingThreadIds));
      await Promise.all(
        uniqueMissingThreadIds.map(async (threadId) => {
          try {
            const result = await commands.getQaThread(threadId);
            if (result.status !== "ok" || isDisposed) {
              return;
            }

            setQaThreadDetails((prev) => {
              if (prev[threadId]) {
                return prev;
              }
              return {
                ...prev,
                [threadId]: result.data,
              };
            });
          } catch (error) {
            console.error("Failed to preload QA thread detail:", error);
          }
        }),
      );
    };

    void loadMissingThreads();

    return () => {
      isDisposed = true;
    };
  }, [historyEntries, qaThreadDetails]);

  useEffect(() => {
    if (activeRecordingId === null) {
      return;
    }

    if (loading) {
      return;
    }

    const exists = historyEntries.some(
      (entry) => entry.id === activeRecordingId,
    );
    if (!exists) {
      disarmActiveIncident("unknown");
    }
  }, [activeRecordingId, historyEntries, disarmActiveIncident, loading]);

  useEffect(() => {
    if (activeRecordingId === null) {
      return;
    }

    const startNode = containerRef.current;
    if (!startNode) {
      return;
    }

    let current: HTMLElement | null = startNode;
    while (current && current !== document.body) {
      const style = window.getComputedStyle(current);
      const canScroll =
        (style.overflowY === "auto" || style.overflowY === "scroll") &&
        current.scrollHeight > current.clientHeight;
      if (canScroll) {
        current.scrollTo({ top: 0, behavior: "smooth" });
        return;
      }
      current = current.parentElement;
    }

    window.scrollTo({ top: 0, behavior: "smooth" });
  }, [activeRecordingId]);

  const loadHistoryEntries = useCallback(async () => {
    try {
      const result = await commands.getHistoryEntries();
      if (result.status === "ok") {
        const previousIds = new Set(
          historyEntriesRef.current.map((entry) => entry.id),
        );
        const newEntries = result.data.filter(
          (entry) => !previousIds.has(entry.id),
        );
        if (newEntries.length > 0) {
          setLastActivatedAtFromEntries(newEntries);
        }
        seedLastActivatedAt(result.data);
        setHistoryEntries(result.data);
        setQaThreadDetails((prev) => {
          const activeThreadIds = new Set(
            result.data
              .map((entry) => entry.qa_thread_id)
              .filter((threadId): threadId is string => Boolean(threadId)),
          );

          if (activeThreadIds.size === 0) {
            return Object.keys(prev).length === 0 ? prev : {};
          }

          let changed = false;
          const next: Record<string, QaThreadDetail> = {};

          for (const [threadId, detail] of Object.entries(prev)) {
            if (activeThreadIds.has(threadId)) {
              next[threadId] = detail;
            } else {
              changed = true;
            }
          }

          if (
            !changed &&
            Object.keys(next).length === Object.keys(prev).length
          ) {
            return prev;
          }

          return next;
        });
      }
    } catch (error) {
      console.error("Failed to load history entries:", error);
    } finally {
      setLoading(false);
    }
  }, [seedLastActivatedAt, setLastActivatedAtFromEntries]);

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

      const unlistenQaThread = await listen<string>(
        "qa-thread-updated",
        (event) => {
          const threadId = event.payload;
          if (!threadId) {
            return;
          }

          if (
            isHeroArmedRef.current &&
            !isInterviewModeRef.current &&
            armedThreadIdRef.current === threadId
          ) {
            clearHeroArmUiOnly();
            commands.clearQaAnswerThread().catch((error) => {
              console.error("Failed to clear QA answer target:", error);
            });
          }

          commands
            .getQaThread(threadId)
            .then((result) => {
              if (result.status !== "ok") {
                setQaThreadDetails((prev) => {
                  if (!prev[threadId]) {
                    return prev;
                  }
                  const next = { ...prev };
                  delete next[threadId];
                  return next;
                });
                return;
              }

              setQaThreadDetails((prev) => ({
                ...prev,
                [threadId]: result.data,
              }));
            })
            .catch((error) => {
              console.error("Failed to refresh QA thread detail:", error);
            });
        },
      );

      // Return cleanup function
      return () => {
        unlistenHistory();
        unlistenSync();
        unlistenQaThread();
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
  }, [clearHeroArmUiOnly, loadHistoryEntries]);

  useEffect(() => {
    let isMounted = true;
    let pollTimer: number | null = null;

    const pollRecordingStatus = async () => {
      try {
        const recording = await commands.isRecording();
        if (isMounted) {
          setIsRecordingActive(recording);
        }
      } catch {
        if (isMounted) {
          setIsRecordingActive(false);
        }
      }
    };

    void pollRecordingStatus();
    pollTimer = window.setInterval(() => {
      void pollRecordingStatus();
    }, 500);

    return () => {
      isMounted = false;
      if (pollTimer !== null) {
        window.clearInterval(pollTimer);
      }
    };
  }, []);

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

  const archiveAudioEntry = async (id: number) => {
    try {
      await commands.archiveHistoryEntry(id);
    } catch (error) {
      console.error("Failed to archive audio entry:", error);
      throw error;
    }
  };

  const armAnswerThread = useCallback((threadId: string) => {
    commands
      .armQaAnswerThread(threadId)
      .then((result) => {
        if (result.status === "ok") {
          setIsHeroArmed(true);
          setArmedThreadId(threadId);
          setHeroRecordError(null);
        } else {
          setHeroRecordError(result.error ?? "Failed to arm recording");
        }
      })
      .catch((error) => {
        console.error("Failed to arm recording:", error);
        setHeroRecordError("Failed to arm recording");
      });
  }, []);

  const handleAnswerNextQuestion = () => {
    const threadId = heroQuestionEntry?.qa_thread_id ?? activeThreadId;
    if (!threadId) {
      return;
    }
    setInterviewMode(true);
    refreshArmTtl();
    armAnswerThread(threadId);
  };

  const handleSubmitHeroTypedAnswer = useCallback(async () => {
    const threadId = heroQuestionEntry?.qa_thread_id ?? activeThreadId;
    if (!threadId || isSubmittingHeroTypedAnswer) {
      return;
    }

    const answer = heroTypedAnswer.trim();
    if (!answer) {
      setHeroTypedAnswerError(
        t("settings.history.answerRequired", "Please enter an answer."),
      );
      return;
    }

    setHeroTypedAnswerError(null);
    setIsSubmittingHeroTypedAnswer(true);

    try {
      if (isHeroArmed) {
        setIsHeroArmed(false);
        setArmedThreadId(null);
        setHeroRecordError(null);
        commands.clearQaAnswerThread().catch((error) => {
          console.error("Failed to clear QA answer target:", error);
        });
      }

      await invoke("submit_qa_text_answer", {
        threadId,
        answer,
      });

      setHeroTypedAnswer("");
      setHeroRecordError(null);
    } catch (error) {
      console.error("Failed to submit typed QA answer:", error);
      setHeroTypedAnswerError(
        t(
          "settings.history.answerSubmitError",
          "Failed to submit answer. Please try again.",
        ),
      );
    } finally {
      setIsSubmittingHeroTypedAnswer(false);
    }
  }, [
    activeThreadId,
    heroQuestionEntry?.qa_thread_id,
    heroTypedAnswer,
    isHeroArmed,
    isSubmittingHeroTypedAnswer,
    t,
  ]);

  useEffect(() => {
    setHeroTypedAnswer("");
    setHeroTypedAnswerError(null);
  }, [activeThreadId, currentQuestionText]);

  const handleCancelHeroArm = useCallback(() => {
    setIsHeroArmed(false);
    setArmedThreadId(null);
    setHeroRecordError(null);
    commands.clearQaAnswerThread().catch((error) => {
      console.error("Failed to clear QA answer target:", error);
    });
  }, []);

  useEffect(() => {
    isHeroArmedRef.current = isHeroArmed;
    armedThreadIdRef.current = armedThreadId;
    isInterviewModeRef.current = isInterviewMode;
  }, [armedThreadId, isHeroArmed, isInterviewMode]);

  useEffect(() => {
    if (!isInterviewMode || !selectedEntry) {
      return;
    }

    if (followUpAvailableCount > 0) {
      return;
    }

    setInterviewMode(false);
    if (isHeroArmed) {
      handleCancelHeroArm();
    }
  }, [
    followUpAvailableCount,
    handleCancelHeroArm,
    isHeroArmed,
    isInterviewMode,
    selectedEntry,
    setInterviewMode,
  ]);

  const handleArmSingleQuestion = useCallback(
    (threadId: string) => {
      setInterviewMode(false);
      refreshArmTtl();
      armAnswerThread(threadId);
    },
    [armAnswerThread, refreshArmTtl, setInterviewMode],
  );

  const handleExitInterviewMode = useCallback(() => {
    setInterviewMode(false);
    if (isHeroArmed) {
      handleCancelHeroArm();
    }
  }, [handleCancelHeroArm, isHeroArmed, setInterviewMode]);

  useEffect(() => {
    if (!isInterviewMode || !activeThreadId) {
      lastAutoArmedThreadIdRef.current = null;
      return;
    }

    if (isHeroArmed || loading) {
      return;
    }

    if (lastAutoArmedThreadIdRef.current === activeThreadId) {
      return;
    }

    lastAutoArmedThreadIdRef.current = activeThreadId;
    armAnswerThread(activeThreadId);
  }, [activeThreadId, armAnswerThread, isHeroArmed, isInterviewMode, loading]);

  useEffect(() => {
    if (previousActiveRecordingId.current === activeRecordingId) {
      return;
    }

    previousActiveRecordingId.current = activeRecordingId;
    if (isHeroArmed) {
      handleCancelHeroArm();
    }
  }, [activeRecordingId, handleCancelHeroArm, isHeroArmed]);

  useEffect(() => {
    const wasRecording = previousIsRecordingActiveRef.current;
    const stoppedRecording = wasRecording && !isRecordingActive;

    if (stoppedRecording && isHeroArmed && !isInterviewMode) {
      clearHeroArmUiOnly();
    }

    previousIsRecordingActiveRef.current = isRecordingActive;
  }, [clearHeroArmUiOnly, isHeroArmed, isInterviewMode, isRecordingActive]);

  useEffect(() => {
    if (!isHeroArmed || !armedThreadId) {
      return;
    }

    if (
      heroQuestionEntry?.qa_thread_id &&
      heroQuestionEntry.qa_thread_id !== armedThreadId
    ) {
      setIsHeroArmed(false);
      setArmedThreadId(null);
      commands.clearQaAnswerThread().catch((error) => {
        console.error("Failed to clear QA answer target:", error);
      });
    }
  }, [isHeroArmed, armedThreadId, heroQuestionEntry?.qa_thread_id]);

  useEffect(() => {
    if (!isHeroArmed || !armedThreadId) {
      return;
    }

    const armedEntry = historyEntries.find(
      (entry) => entry.qa_thread_id === armedThreadId,
    );

    if (!armedEntry) {
      setIsHeroArmed(false);
      setArmedThreadId(null);
      setHeroRecordError(null);
      commands.clearQaAnswerThread().catch((error) => {
        console.error("Failed to clear QA answer target:", error);
      });
      return;
    }

    if (!isInterviewMode) {
      return;
    }

    const shouldStayArmed = armedEntry.qa_thread_id === activeThreadId;
    if (!shouldStayArmed && armedEntry.qa_status !== "needs_answer") {
      setIsHeroArmed(false);
      setArmedThreadId(null);
      setHeroRecordError(null);
      commands.clearQaAnswerThread().catch((error) => {
        console.error("Failed to clear QA answer target:", error);
      });
    }
  }, [
    activeThreadId,
    historyEntries,
    isHeroArmed,
    armedThreadId,
    isInterviewMode,
  ]);

  useEffect(() => {
    if (activeRecordingId === null) {
      return;
    }

    const entry = historyEntries.find((item) => item.id === activeRecordingId);
    if (!entry?.qa_thread_id) {
      return;
    }

    if (qaThreadDetails[entry.qa_thread_id]) {
      return;
    }

    commands
      .getQaThread(entry.qa_thread_id)
      .then((result) => {
        if (result.status === "ok") {
          setQaThreadDetails((prev) => ({
            ...prev,
            [entry.qa_thread_id as string]: result.data,
          }));
        }
      })
      .catch((error) => {
        console.error("Failed to load QA thread detail:", error);
      });
  }, [activeRecordingId, historyEntries, qaThreadDetails]);

  const recordBinding = settings?.bindings?.transcribe?.current_binding;
  const formattedHotkey = recordBinding
    ? recordBinding
        .split("+")
        .map((part) => part.trim())
        .filter(Boolean)
        .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
        .join("+")
    : null;
  const appendHotkeyInstruction = formattedHotkey
    ? t(
        "settings.history.appendHotkeyInstruction",
        `Press ${formattedHotkey} to append.`,
      )
    : t(
        "settings.history.appendHotkeyInstructionGeneric",
        "Press your record hotkey to append.",
      );

  const answerHotkeyInstruction = formattedHotkey
    ? t(
        "settings.history.answerHotkeyInstruction",
        `Press ${formattedHotkey} to answer.`,
      )
    : t(
        "settings.history.answerHotkeyInstructionGeneric",
        "Press your record hotkey to answer.",
      );

  const hasHeroNarrative = Boolean(
    selectedEntry?.draft_narrative &&
      selectedEntry.draft_narrative.trim().length > 0,
  );
  const canHeroRegenerate = Boolean(selectedEntry?.qa_thread_id);

  const closeMoreMenu = useCallback((restoreFocus = true) => {
    setIsMoreMenuOpen(false);
    setIsHeroDeleteArmed(false);
    if (restoreFocus) {
      window.setTimeout(() => {
        moreMenuButtonRef.current?.focus();
      }, 0);
    }
  }, []);

  const focusMenuItem = useCallback(
    (startIndex: number, direction: 1 | -1 = 1) => {
      const items = moreMenuItemRefs.current;
      if (items.length === 0) {
        return;
      }
      let index = startIndex;
      for (let i = 0; i < items.length; i += 1) {
        if (index < 0) {
          index = items.length - 1;
        }
        if (index >= items.length) {
          index = 0;
        }
        const candidate = items[index];
        if (candidate && !candidate.disabled) {
          candidate.focus();
          setMoreMenuIndex(index);
          return;
        }
        index += direction;
      }
    },
    [],
  );

  const registerMoreMenuItem = useCallback(
    (index: number) => (node: HTMLButtonElement | null) => {
      moreMenuItemRefs.current[index] = node;
    },
    [],
  );

  const handleMoreMenuKeyDown = useCallback(
    (event: React.KeyboardEvent<HTMLDivElement>) => {
      if (event.key === "Escape") {
        event.preventDefault();
        closeMoreMenu();
        return;
      }
      if (event.key === "ArrowDown") {
        event.preventDefault();
        focusMenuItem(moreMenuIndex + 1, 1);
      }
      if (event.key === "ArrowUp") {
        event.preventDefault();
        focusMenuItem(moreMenuIndex - 1, -1);
      }
      if (event.key === "Home") {
        event.preventDefault();
        focusMenuItem(0, 1);
      }
      if (event.key === "End") {
        event.preventDefault();
        focusMenuItem(moreMenuItemRefs.current.length - 1, -1);
      }
    },
    [closeMoreMenu, focusMenuItem, moreMenuIndex],
  );

  const handleHeroCopyNarrative = useCallback(() => {
    if (!hasHeroNarrative) {
      return;
    }
    activeEntryActionsRef.current?.copyNarrative();
    setCopyIndicator("narrative");
    window.setTimeout(() => setCopyIndicator(null), 2000);
  }, [hasHeroNarrative]);

  const handleHeroCopyFullReport = useCallback(() => {
    if (!hasHeroNarrative) {
      return;
    }
    activeEntryActionsRef.current?.copyFullReport();
    setCopyIndicator("report");
    window.setTimeout(() => setCopyIndicator(null), 2000);
  }, [hasHeroNarrative]);

  const handleHeroDeleteEntry = useCallback(() => {
    const nextArmed = activeEntryActionsRef.current?.deleteEntry() ?? false;
    setIsHeroDeleteArmed(nextArmed);
    if (!nextArmed) {
      closeMoreMenu();
    }
  }, [closeMoreMenu]);

  useEffect(() => {
    setCopyIndicator(null);
    setIsMoreMenuOpen(false);
    setIsHeroDeleteArmed(false);
  }, [activeRecordingId]);

  useEffect(() => {
    if (!isMoreMenuOpen) {
      return;
    }
    const handleClickOutside = (event: MouseEvent) => {
      if (
        moreMenuRef.current &&
        !moreMenuRef.current.contains(event.target as Node) &&
        !moreMenuButtonRef.current?.contains(event.target as Node)
      ) {
        closeMoreMenu(false);
      }
    };
    document.addEventListener("mousedown", handleClickOutside);
    return () => document.removeEventListener("mousedown", handleClickOutside);
  }, [closeMoreMenu, isMoreMenuOpen]);

  useEffect(() => {
    if (!isMoreMenuOpen) {
      return;
    }
    setIsHeroDeleteArmed(
      activeEntryActionsRef.current?.getDeleteArmed() ?? false,
    );
    window.setTimeout(() => {
      focusMenuItem(0, 1);
    }, 0);
  }, [focusMenuItem, isMoreMenuOpen]);

  const moreMenuItems = [
    {
      key: "delete-entry",
      label: isHeroDeleteArmed
        ? t("settings.history.archiveConfirm", "Archive Entry (Confirm)")
        : t("settings.history.archiveEntry", "Archive Entry"),
      onSelect: handleHeroDeleteEntry,
      disabled: false,
      destructive: true,
    },
  ];
  const moreMenuId = "active-incident-menu";
  const deleteMenuLabel = moreMenuItems[0].label;

  const handleMoreMenuButtonKeyDown = useCallback(
    (event: React.KeyboardEvent<HTMLButtonElement>) => {
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        setIsMoreMenuOpen(true);
      }
    },
    [],
  );

  const handleHeroTypedAnswerChange = useCallback(
    (value: string) => {
      setHeroTypedAnswer(value);
      if (heroTypedAnswerError) {
        setHeroTypedAnswerError(null);
      }
    },
    [heroTypedAnswerError],
  );

  const handleHeroTypedAnswerSubmit = useCallback(() => {
    void handleSubmitHeroTypedAnswer();
  }, [handleSubmitHeroTypedAnswer]);

  const entryRenderProps = useMemo<HistoryEntryRenderProps>(
    () => ({
      activeRecordingId,
      isInterviewMode,
      isHeroArmed,
      armedThreadId,
      isRecordingActive,
      showStatusIndicators: settings?.debug_mode ?? false,
      qaThreadDetails,
      onSelectEntry: armActiveIncident,
      onCollapseEntry: () => disarmActiveIncident("unknown"),
      onCopyContent: copyToClipboard,
      getAudioUrl,
      deleteAudio: archiveAudioEntry,
      onArmQuestion: handleArmSingleQuestion,
      onCancelQuestionArm: handleCancelHeroArm,
      answerHotkeyInstruction,
      questionArmError: heroRecordError,
    }),
    [
      activeRecordingId,
      archiveAudioEntry,
      answerHotkeyInstruction,
      armActiveIncident,
      armedThreadId,
      copyToClipboard,
      disarmActiveIncident,
      getAudioUrl,
      handleArmSingleQuestion,
      handleCancelHeroArm,
      heroRecordError,
      isHeroArmed,
      isInterviewMode,
      isRecordingActive,
      qaThreadDetails,
      settings?.debug_mode,
    ],
  );

  const renderQueueEntry = useCallback(
    (entry: HistoryEntry) => (
      <HistoryEntryComponent
        key={entry.id}
        entry={entry}
        threadDetail={
          entry.qa_thread_id ? qaThreadDetails[entry.qa_thread_id] : undefined
        }
        isExpanded={activeRecordingId === entry.id}
        onSelect={() => armActiveIncident(entry.id)}
        onCollapse={() => disarmActiveIncident("unknown")}
        showStatusIndicators={entryRenderProps.showStatusIndicators}
        isRecordingActive={
          entryRenderProps.isRecordingActive &&
          entryRenderProps.activeRecordingId === entry.id
        }
        onCopyContent={entryRenderProps.onCopyContent}
        getAudioUrl={entryRenderProps.getAudioUrl}
        deleteAudio={entryRenderProps.deleteAudio}
        onArmQuestion={entryRenderProps.onArmQuestion}
        isQuestionArmActive={isEntryQuestionArmActive(entry, entryRenderProps)}
        onCancelQuestionArm={entryRenderProps.onCancelQuestionArm}
        answerHotkeyInstruction={entryRenderProps.answerHotkeyInstruction}
        questionArmError={entryRenderProps.questionArmError}
      />
    ),
    [
      activeRecordingId,
      armActiveIncident,
      disarmActiveIncident,
      entryRenderProps,
      qaThreadDetails,
    ],
  );

  if (loading) {
    return (
      <div className="max-w-3xl w-full mx-auto space-y-6">
        <div className="space-y-2">
          <div className="flex items-center gap-3">
            <h2 className="text-lg font-semibold text-text">
              {t("settings.history.title")}
            </h2>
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
          <div className="flex items-center gap-3">
            <h2 className="text-lg font-semibold text-text">
              {t("settings.history.title")}
            </h2>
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
    <div ref={containerRef} className="max-w-3xl w-full mx-auto space-y-6">
      <div className="space-y-2">
        <div className="flex items-center gap-3">
          <h2 className="text-lg font-semibold text-text">
            {t("settings.history.title")}
          </h2>
        </div>
        <HistoryHeroSection
          selectedEntry={selectedEntry}
          activeIncidentLabel={activeIncidentLabel}
          isInterviewMode={isInterviewMode}
          followUpAvailableCount={followUpAvailableCount}
          needsAttentionLabel={needsAttentionLabel}
          readyForReviewLabel={readyForReviewLabel}
          appendHotkeyInstruction={appendHotkeyInstruction}
          answerHotkeyInstruction={answerHotkeyInstruction}
          hasHeroNarrative={hasHeroNarrative}
          copyIndicator={copyIndicator}
          onCopyNarrative={handleHeroCopyNarrative}
          onCopyFullReport={handleHeroCopyFullReport}
          moreMenuRef={moreMenuRef}
          moreMenuButtonRef={moreMenuButtonRef}
          isMoreMenuOpen={isMoreMenuOpen}
          onToggleMoreMenu={() => setIsMoreMenuOpen((prev) => !prev)}
          moreMenuId={moreMenuId}
          moreMenuButtonIcon={moreMenuButtonIcon}
          onMoreMenuKeyDown={handleMoreMenuKeyDown}
          onMoreMenuButtonKeyDown={handleMoreMenuButtonKeyDown}
          registerMoreMenuItem={registerMoreMenuItem}
          isHeroDeleteArmed={isHeroDeleteArmed}
          onSelectDelete={handleHeroDeleteEntry}
          deleteMenuLabel={deleteMenuLabel}
          questionNumber={questionNumber}
          totalQuestionCount={totalQuestionCount}
          currentQuestionText={currentQuestionText}
          heroTypedAnswer={heroTypedAnswer}
          onHeroTypedAnswerChange={handleHeroTypedAnswerChange}
          onHeroTypedAnswerSubmit={handleHeroTypedAnswerSubmit}
          isSubmittingHeroTypedAnswer={isSubmittingHeroTypedAnswer}
          isHeroArmed={isHeroArmed}
          onAnswerNextQuestion={handleAnswerNextQuestion}
          onCancelHeroArm={handleCancelHeroArm}
          onExitInterviewMode={handleExitInterviewMode}
          heroTypedAnswerError={heroTypedAnswerError}
          heroRecordError={heroRecordError}
          needsAttentionCount={needsAttentionCount}
          showReadyHero={Boolean(heroReadyEntry)}
        />
        <div className="space-y-6">
          {activeEntry ? (
            <HistoryEntryComponentImpl
              key={`active-${activeEntry.id}`}
              ref={activeEntryActionsRef}
              entry={activeEntry}
              threadDetail={
                activeEntry.qa_thread_id
                  ? qaThreadDetails[activeEntry.qa_thread_id]
                  : undefined
              }
              isExpanded={true}
              onSelect={() => armActiveIncident(activeEntry.id)}
              onCollapse={() => disarmActiveIncident("unknown")}
              showStatusIndicators={settings?.debug_mode ?? false}
              isRecordingActive={
                isRecordingActive && activeRecordingId === activeEntry.id
              }
              onCopyContent={copyToClipboard}
              getAudioUrl={getAudioUrl}
              deleteAudio={archiveAudioEntry}
              onArmQuestion={handleArmSingleQuestion}
              isQuestionArmActive={
                !isInterviewMode &&
                isHeroArmed &&
                armedThreadId === activeEntry.qa_thread_id
              }
              onCancelQuestionArm={handleCancelHeroArm}
              answerHotkeyInstruction={answerHotkeyInstruction}
              questionArmError={heroRecordError}
            />
          ) : null}
          {HISTORY_QUEUE_GROUP_ORDER.map((groupKey) => {
            const entries = queueGroups[groupKey];
            if (entries.length === 0) {
              return null;
            }

            const label = getHistoryQueueGroupLabel(groupKey, queueGroupLabels);

            return (
              <HistoryQueueGroupSection
                key={groupKey}
                label={label}
                entries={entries}
                renderEntry={renderQueueEntry}
              />
            );
          })}
        </div>
      </div>
    </div>
  );
};

export const HistoryEntryComponent = HistoryEntryComponentImpl;
