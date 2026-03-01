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
    const entriesWithThreads = historyEntries.filter((entry) => entry.qa_thread_id);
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

          if (!changed && Object.keys(next).length === Object.keys(prev).length) {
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
        {selectedEntry ? (
          <div className="recordings-hero rounded-lg border border-mid-gray/30 bg-background p-6 shadow-md">
            <div className="flex flex-col gap-4">
              <div className="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                <div className="space-y-1">
                  <div className="text-base font-semibold text-text/90">
                    {activeIncidentLabel ??
                      t(
                        "settings.history.activeIncidentFallback",
                        "Selected recording",
                      )}
                  </div>
                  <div className="text-xs text-text/60">
                    {isInterviewMode || followUpAvailableCount > 0
                      ? needsAttentionLabel
                      : readyForReviewLabel}
                  </div>
                  {!isInterviewMode && followUpAvailableCount === 0 ? (
                    <>
                      <div className="text-xs text-text/60">
                        {t(
                          "settings.history.followUpCompleteStatus",
                          "No follow-ups needed.",
                        )}
                      </div>
                      <div className="text-[10px] text-text/50">
                        {appendHotkeyInstruction}
                      </div>
                    </>
                  ) : null}
                </div>
                <div className="flex items-center gap-2 flex-wrap justify-end">
                  <Button
                    size="sm"
                    onClick={handleHeroCopyNarrative}
                    disabled={!hasHeroNarrative}
                    className="h-7 whitespace-nowrap"
                  >
                    {copyIndicator === "narrative"
                      ? t("settings.history.copiedLabel", "Copied")
                      : t("settings.history.copyForRms")}
                  </Button>
                  <Button
                    size="sm"
                    variant="secondary"
                    onClick={handleHeroCopyFullReport}
                    disabled={!hasHeroNarrative}
                    className="h-7 whitespace-nowrap"
                  >
                    {copyIndicator === "report"
                      ? t("settings.history.copiedLabel", "Copied")
                      : t("settings.history.copyFullReportWithQa")}
                  </Button>
                  <div className="relative" ref={moreMenuRef}>
                    <button
                      type="button"
                      ref={moreMenuButtonRef}
                      aria-haspopup="menu"
                      aria-expanded={isMoreMenuOpen}
                      aria-controls={moreMenuId}
                      aria-label={t(
                        "settings.history.moreMenuButton",
                        "More options",
                      )}
                      className="h-7 w-8 rounded border border-transparent text-sm font-medium text-text/70 transition-colors hover:bg-mid-gray/10 hover:border-logo-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/30"
                      onClick={() => setIsMoreMenuOpen((prev) => !prev)}
                      onKeyDown={(event) => {
                        if (
                          event.key === "ArrowDown" ||
                          event.key === "ArrowUp"
                        ) {
                          event.preventDefault();
                          setIsMoreMenuOpen(true);
                        }
                      }}
                    >
                      <span aria-hidden="true">{moreMenuButtonIcon}</span>
                    </button>
                    {isMoreMenuOpen ? (
                      <div
                        id={moreMenuId}
                        role="menu"
                        aria-orientation="vertical"
                        className="absolute right-0 top-full z-50 mt-2 w-56 rounded-md border border-mid-gray/30 bg-background shadow-lg"
                        onKeyDown={handleMoreMenuKeyDown}
                      >
                        <button
                          type="button"
                          role="menuitem"
                          ref={registerMoreMenuItem(0)}
                          onClick={moreMenuItems[0].onSelect}
                          className={`w-full px-3 py-2 text-left text-sm transition-colors ${
                            isHeroDeleteArmed
                              ? "text-red-100 bg-red-500/15 border border-red-400/60"
                              : "text-red-200 hover:bg-red-500/10"
                          }`}
                        >
                          {moreMenuItems[0].label}
                        </button>
                      </div>
                    ) : null}
                  </div>
                </div>
              </div>
              {isInterviewMode ? (
                <div>
                  <div className="text-[11px] font-semibold tracking-[0.2em] text-mid-gray">
                    {questionNumber && totalQuestionCount
                      ? t(
                          "settings.history.questionCountLabel",
                          `Question ${questionNumber} of ${totalQuestionCount}`,
                        )
                      : t("settings.history.nextQuestionLabel")}
                  </div>
                  <div className="mt-2 text-base text-text/90 whitespace-pre-wrap">
                    {currentQuestionText ??
                      t(
                        "settings.history.waitingForQuestion",
                        "Waiting for next question...",
                      )}
                  </div>
                  <div className="mt-4 space-y-3">
                    <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
                      <input
                        type="text"
                        value={heroTypedAnswer}
                        onChange={(event) => {
                          setHeroTypedAnswer(event.target.value);
                          if (heroTypedAnswerError) {
                            setHeroTypedAnswerError(null);
                          }
                        }}
                        onKeyDown={(event) => {
                          if (event.key === "Enter") {
                            event.preventDefault();
                            void handleSubmitHeroTypedAnswer();
                          }
                        }}
                        placeholder={t(
                          "settings.history.typeAnswerPlaceholder",
                          "Type your answer",
                        )}
                        className="w-full rounded-md border border-mid-gray/20 bg-mid-gray/3 px-3 py-2 text-sm text-text/90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/30"
                        disabled={isSubmittingHeroTypedAnswer}
                      />
                      <Button
                        onClick={() => void handleSubmitHeroTypedAnswer()}
                        disabled={
                          isSubmittingHeroTypedAnswer ||
                          heroTypedAnswer.trim().length === 0
                        }
                        className="whitespace-nowrap"
                      >
                        {isSubmittingHeroTypedAnswer
                          ? t("settings.history.confirmingAnswer", "Confirming...")
                          : t("settings.history.confirmAnswer", "Confirm")}
                      </Button>
                    </div>
                    <div className="flex flex-wrap items-center gap-3">
                      <Button
                        onClick={handleAnswerNextQuestion}
                        disabled={isHeroArmed}
                      >
                        {isHeroArmed
                          ? t(
                              "settings.history.waitingForHotkey",
                              "Waiting for hotkey...",
                            )
                          : t("settings.history.answerQuestion")}
                      </Button>
                      {isHeroArmed ? (
                        <Button
                          size="sm"
                          variant="ghost"
                          onClick={handleCancelHeroArm}
                          className="text-text/70 hover:text-text"
                        >
                          {t("settings.history.cancel", "Cancel")}
                        </Button>
                      ) : null}
                      <Button
                        size="sm"
                        variant="ghost"
                        onClick={handleExitInterviewMode}
                        className="text-text/70 hover:text-text"
                      >
                        {t("settings.history.exitQuestions", "Exit questions")}
                      </Button>
                    </div>
                    <div className="mt-2 text-xs text-text/60">
                      {answerHotkeyInstruction}
                    </div>
                    {heroTypedAnswerError ? (
                      <div className="text-xs text-red-300">{heroTypedAnswerError}</div>
                    ) : null}
                  </div>
                  {heroRecordError ? (
                    <div className="pt-3 text-xs text-red-300">
                      {heroRecordError}
                    </div>
                  ) : null}
                </div>
              ) : followUpAvailableCount > 0 ? (
                <div className="space-y-3">
                  <div>
                    <div className="text-base text-text/90">
                      {t(
                        "settings.history.followUpAvailable",
                        `${followUpAvailableCount} follow-up questions available`,
                        { count: followUpAvailableCount },
                      )}
                    </div>
                    <div className="mt-1 text-xs text-text/60">
                      {t(
                        "settings.history.followUpHelper",
                        "Answering them will help complete the report.",
                      )}
                    </div>
                  </div>
                  <div className="text-xs text-text/60">
                    {appendHotkeyInstruction}
                  </div>
                </div>
              ) : null}
            </div>
          </div>
        ) : needsAttentionCount > 0 ? (
          <div className="recordings-hero rounded-lg border border-mid-gray/20 bg-background/60 p-6 shadow-sm">
            <div className="text-[11px] font-semibold tracking-[0.2em] text-mid-gray">
              {t("settings.history.needsAttentionLabel", "Needs attention")}
            </div>
            <div className="mt-2 text-base text-text/80">
              {needsAttentionCount === 1
                ? t(
                    "settings.history.needsAttentionSingle",
                    "1 incident needs clarification.",
                  )
                : t(
                    "settings.history.needsAttentionPlural",
                    `${needsAttentionCount} incidents need clarification.`,
                    { count: needsAttentionCount },
                  )}
            </div>
            <div className="mt-2 text-xs text-text/60">
              {t(
                "settings.history.needsAttentionSelect",
                "Select an incident to answer follow-up questions.",
              )}
            </div>
          </div>
        ) : heroReadyEntry ? (
          <div className="recordings-hero rounded-lg border border-mid-gray/20 bg-background/60 p-6 shadow-sm">
            <div className="text-[11px] font-semibold tracking-[0.2em] text-mid-gray">
              {t("settings.history.readyLabel", "Nothing requires action.")}
            </div>
            <div className="mt-2 text-base text-text/80">
              {t(
                "settings.history.readyDetail",
                "Select a note below to review or edit.",
              )}
            </div>
            <div className="mt-2 text-xs text-text/50">
              {t(
                "settings.history.readyHint",
                "Press Ctrl+Space to start a new note.",
              )}
            </div>
          </div>
        ) : null}
        <div className="space-y-6">
          {activeEntry ? (
            <HistoryEntryComponent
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
                    threadDetail={
                      entry.qa_thread_id
                        ? qaThreadDetails[entry.qa_thread_id]
                        : undefined
                    }
                    isExpanded={activeRecordingId === entry.id}
                    onSelect={() => armActiveIncident(entry.id)}
                    onCollapse={() => disarmActiveIncident("unknown")}
                    showStatusIndicators={settings?.debug_mode ?? false}
                    isRecordingActive={
                      isRecordingActive && activeRecordingId === entry.id
                    }
                    onCopyContent={copyToClipboard}
                    getAudioUrl={getAudioUrl}
                    deleteAudio={archiveAudioEntry}
                    onArmQuestion={handleArmSingleQuestion}
                    isQuestionArmActive={
                      !isInterviewMode &&
                      isHeroArmed &&
                      armedThreadId === entry.qa_thread_id
                    }
                    onCancelQuestionArm={handleCancelHeroArm}
                    answerHotkeyInstruction={answerHotkeyInstruction}
                    questionArmError={heroRecordError}
                  />
                ))}
              </div>
            </div>
          ) : null}
          {queueGroups.analyzing.length > 0 ? (
            <div className="recordings-queue-group space-y-3">
              <div className="recordings-queue-header px-1 text-[11px] font-semibold tracking-[0.2em] text-mid-gray uppercase">
                {analyzingLabel}
              </div>
              <div className="space-y-4">
                {queueGroups.analyzing.map((entry) => (
                  <HistoryEntryComponent
                    key={entry.id}
                    entry={entry}
                    threadDetail={
                      entry.qa_thread_id
                        ? qaThreadDetails[entry.qa_thread_id]
                        : undefined
                    }
                    isExpanded={activeRecordingId === entry.id}
                    onSelect={() => armActiveIncident(entry.id)}
                    onCollapse={() => disarmActiveIncident("unknown")}
                    showStatusIndicators={settings?.debug_mode ?? false}
                    isRecordingActive={
                      isRecordingActive && activeRecordingId === entry.id
                    }
                    onCopyContent={copyToClipboard}
                    getAudioUrl={getAudioUrl}
                    deleteAudio={archiveAudioEntry}
                    onArmQuestion={handleArmSingleQuestion}
                    isQuestionArmActive={
                      !isInterviewMode &&
                      isHeroArmed &&
                      armedThreadId === entry.qa_thread_id
                    }
                    onCancelQuestionArm={handleCancelHeroArm}
                    answerHotkeyInstruction={answerHotkeyInstruction}
                    questionArmError={heroRecordError}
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
                    threadDetail={
                      entry.qa_thread_id
                        ? qaThreadDetails[entry.qa_thread_id]
                        : undefined
                    }
                    isExpanded={activeRecordingId === entry.id}
                    onSelect={() => armActiveIncident(entry.id)}
                    onCollapse={() => disarmActiveIncident("unknown")}
                    showStatusIndicators={settings?.debug_mode ?? false}
                    isRecordingActive={
                      isRecordingActive && activeRecordingId === entry.id
                    }
                    onCopyContent={copyToClipboard}
                    getAudioUrl={getAudioUrl}
                    deleteAudio={archiveAudioEntry}
                    onArmQuestion={handleArmSingleQuestion}
                    isQuestionArmActive={
                      !isInterviewMode &&
                      isHeroArmed &&
                      armedThreadId === entry.qa_thread_id
                    }
                    onCancelQuestionArm={handleCancelHeroArm}
                    answerHotkeyInstruction={answerHotkeyInstruction}
                    questionArmError={heroRecordError}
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
                    threadDetail={
                      entry.qa_thread_id
                        ? qaThreadDetails[entry.qa_thread_id]
                        : undefined
                    }
                    isExpanded={activeRecordingId === entry.id}
                    onSelect={() => armActiveIncident(entry.id)}
                    onCollapse={() => disarmActiveIncident("unknown")}
                    showStatusIndicators={settings?.debug_mode ?? false}
                    isRecordingActive={
                      isRecordingActive && activeRecordingId === entry.id
                    }
                    onCopyContent={copyToClipboard}
                    getAudioUrl={getAudioUrl}
                    deleteAudio={archiveAudioEntry}
                    onArmQuestion={handleArmSingleQuestion}
                    isQuestionArmActive={
                      !isInterviewMode &&
                      isHeroArmed &&
                      armedThreadId === entry.qa_thread_id
                    }
                    onCancelQuestionArm={handleCancelHeroArm}
                    answerHotkeyInstruction={answerHotkeyInstruction}
                    questionArmError={heroRecordError}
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
  threadDetail?: QaThreadDetail;
  isExpanded: boolean;
  onSelect: () => void;
  onCollapse: () => void;
  showStatusIndicators: boolean;
  isRecordingActive: boolean;
  onCopyContent: (text: string) => void;
  getAudioUrl: (fileName: string) => Promise<string | null>;
  deleteAudio: (id: number) => Promise<void>;
  onArmQuestion?: (threadId: string) => void;
  isQuestionArmActive?: boolean;
  onCancelQuestionArm?: () => void;
  answerHotkeyInstruction?: string;
  questionArmError?: string | null;
}

export const HistoryEntryComponent = React.forwardRef<
  HistoryEntryActionsHandle,
  HistoryEntryProps
>(
  (
    {
      entry,
      threadDetail,
      isExpanded,
      onSelect,
      onCollapse,
      showStatusIndicators,
      isRecordingActive,
      onCopyContent,
      getAudioUrl,
      deleteAudio,
      onArmQuestion,
      isQuestionArmActive = false,
      onCancelQuestionArm,
      answerHotkeyInstruction,
      questionArmError,
    },
    ref,
  ) => {
    const { t, i18n } = useTranslation();
    const {
      listVersions,
      getVersion,
      createFromLlm,
      createFromManual,
      finalizeVersion,
      submitPassOn,
    } = useReportVersions();
    const { settings } = useSettings();
    const [isDeleteArmed, setIsDeleteArmed] = useState(false);
    const deleteArmTimer = useRef<number | null>(null);
    const [isRegeneratingQuestions, setIsRegeneratingQuestions] =
      useState(false);
    const [regenerateError, setRegenerateError] = useState<string | null>(null);
    const [isRegeneratingNarrative, setIsRegeneratingNarrative] =
      useState(false);
    const [regenerateNarrativeError, setRegenerateNarrativeError] = useState<
      string | null
    >(null);
    const [reportVersions, setReportVersions] = useState<ReportVersionSummary[]>(
      [],
    );
    const [selectedVersionId, setSelectedVersionId] = useState<string | null>(
      null,
    );
    const [selectedVersionStatus, setSelectedVersionStatus] = useState<
      "draft" | "final" | null
    >(null);
    const [selectedVersionContent, setSelectedVersionContent] =
      useState<string>("");
    const [draftReportContent, setDraftReportContent] = useState<string>("");
    const [isDraftDirty, setIsDraftDirty] = useState(false);
    const [isLoadingVersions, setIsLoadingVersions] = useState(false);
    const [isSavingDraft, setIsSavingDraft] = useState(false);
    const [isFinalizingReport, setIsFinalizingReport] = useState(false);
    const [isMakingEditableCopy, setIsMakingEditableCopy] = useState(false);
    const [isSubmittingPassOn, setIsSubmittingPassOn] = useState(false);
    const [passOnStatus, setPassOnStatus] = useState<PassOnStatus | null>(null);
    const [passOnUiState, setPassOnUiState] = useState<
      "idle" | "sending" | "sent"
    >("idle");
    const [reportVersionError, setReportVersionError] = useState<string | null>(
      null,
    );
    const preferredVersionIdRef = useRef<string | null>(null);
    const [armedQuestionKey, setArmedQuestionKey] = useState<string | null>(null);
    const [typedAnswersByQuestionKey, setTypedAnswersByQuestionKey] = useState<
      Record<string, string>
    >({});
    const [submittingQuestionKey, setSubmittingQuestionKey] = useState<
      string | null
    >(null);
    const [typedAnswerError, setTypedAnswerError] = useState<string | null>(null);
    const [hasAskedFollowUp, setHasAskedFollowUp] = useState(false);
    const [hasCreatedDraft, setHasCreatedDraft] = useState(false);
    const [hasFinalizedReport, setHasFinalizedReport] = useState(false);
    const notAnsweredLabel = "Not yet answered.";
    const canRegenerateQuestions = Boolean(entry.qa_thread_id);
    const canRegenerateNarrative = Boolean(entry.qa_thread_id);

    const handleLoadAudio = useCallback(
      () => getAudioUrl(entry.file_name),
      [getAudioUrl, entry.file_name],
    );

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
        console.error("Failed to archive entry:", error);
        alert(t("settings.history.archiveError"));
      }
    };

    const formattedDate = formatDateTime(
      String(entry.timestamp),
      i18n.language,
    );
    const entryWithCleanup = entry as HistoryEntryWithCleanup;
    const cleanupJson = entryWithCleanup.transcript_json;
    const cleanedTranscript = (entryWithCleanup.transcript_clean ?? "").trim();
    const hasCleanedTranscript = cleanedTranscript.length > 0;
    const qaStatus = entry.qa_status ?? "";
    const draftNarrativeText = (entry.draft_narrative ?? "").trim();
    const hasDraftNarrative = draftNarrativeText.length > 0;
    const isCleanupActive =
      (settings?.post_process_cleanup_enabled ?? false) &&
      Boolean(entry.qa_thread_id) &&
      qaStatus === "captured" &&
      !hasCleanedTranscript;
    const entryTitle = entry.title?.trim() ?? "";
    const hasGeneratedTitle = Boolean(cleanupJson && entryTitle.length > 0);
    const collapsedPrimaryTitle = hasGeneratedTitle ? entryTitle : formattedDate;
    const needsAttention = Boolean(
      entry.qa_current_question && entry.qa_thread_id,
    );
    const autoAiPipelineEnabled = settings?.auto_ai_pipeline_enabled ?? true;
    const isManualIdleCaptured =
      !autoAiPipelineEnabled &&
      entry.qa_status === "captured" &&
      !entry.qa_current_question &&
      !hasDraftNarrative;
    const isReadyForReview =
      isManualIdleCaptured ||
      (!autoAiPipelineEnabled && entry.qa_status === "ready_for_final");
    const isAutoFinalizingState =
      autoAiPipelineEnabled &&
      (entry.qa_status === "ready_for_final" ||
        (entry.qa_status === "captured" && !isManualIdleCaptured));
    const isFinalizing =
      isRegeneratingQuestions ||
      isAutoFinalizingState;
    const entryStateLabel = needsAttention
      ? "Needs attention"
      : isCleanupActive
        ? t("settings.history.cleanupInProgress", "Cleaning transcript")
      : isFinalizing
        ? "Finalizing report"
        : isReadyForReview
          ? "Ready for review"
          : "Report is ready";
    const attentionSublabel = needsAttention ? "" : null;
    const isNarrativeGenerating = isRegeneratingNarrative || isFinalizing;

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
    const displayTranscriptText = hasCleanedTranscript
      ? cleanedTranscript
      : transcriptText;

    const qaItems = useMemo(() => {
      if (threadDetail?.pending_questions.length) {
        const answerMap = new Map<string, string | null>();
        threadDetail.qa_entries.forEach((item) => {
          answerMap.set(item.question, item.answer?.trim() ?? null);
        });

        if (answerMap.size === 0) {
          qaPairs.forEach((item) => {
            answerMap.set(item.question, item.answer ?? null);
          });
        }

        return threadDetail.pending_questions.map((pending) => ({
          pendingQuestionId: pending.id,
          question: pending.question,
          answer: answerMap.get(pending.question) ?? null,
          status: pending.status,
        }));
      }

      const items = qaPairs.map((item) => ({
        pendingQuestionId: undefined,
        question: item.question,
        answer: item.answer,
        status: "answered",
      }));
      if (entry.qa_current_question) {
        const exists = items.some(
          (item) => item.question === entry.qa_current_question,
        );
        if (!exists) {
          items.push({
            pendingQuestionId: undefined,
            question: entry.qa_current_question,
            answer: null,
            status: "unanswered",
          });
        }
      }
      return items;
    }, [qaPairs, entry.qa_current_question, threadDetail?.pending_questions]);

    const hasSelectedVersion = selectedVersionId !== null;
    const isSelectedDraft = selectedVersionStatus === "draft";
    const isSelectedFinal = selectedVersionStatus === "final";
    const currentDraft = useMemo(() => {
      const draftVersions = reportVersions.filter(
        (version) => version.status === "draft",
      );
      if (draftVersions.length === 0) {
        return null;
      }

      return [...draftVersions].sort((first, second) => {
        if (first.version_number !== second.version_number) {
          return second.version_number - first.version_number;
        }
        return second.created_at - first.created_at;
      })[0];
    }, [reportVersions]);
    const isCurrentDraftSelected =
      isSelectedDraft &&
      selectedVersionId !== null &&
      currentDraft?.id === selectedVersionId;
    const isOlderDraftSelected =
      isSelectedDraft &&
      selectedVersionId !== null &&
      currentDraft !== null &&
      currentDraft.id !== selectedVersionId;
    const latestFinalVersionId = useMemo(() => {
      const finalVersions = reportVersions.filter(
        (version) => version.status === "final",
      );
      if (finalVersions.length === 0) {
        return null;
      }

      return [...finalVersions].sort(
        (first, second) => second.version_number - first.version_number,
      )[0].id;
    }, [reportVersions]);
    const sendTargetFinalVersionId = isSelectedFinal
      ? selectedVersionId
      : null;
    const isSaveDraftEnabled =
      isCurrentDraftSelected &&
      !isSavingDraft &&
      !isFinalizingReport &&
      draftReportContent.trim().length > 0 &&
      isDraftDirty;
    const activeDraftContent = isDraftDirty
      ? draftReportContent.trim()
      : selectedVersionContent.trim();
    const hasVersionDraftContent = activeDraftContent.length > 0;

    const loadVersionById = useCallback(
      async (versionId: string) => {
        const version = await getVersion(versionId);
        setSelectedVersionId(version.id);
        setSelectedVersionStatus(version.status);
        setSelectedVersionContent(version.content);
        setDraftReportContent(version.content);
        setIsDraftDirty(false);
      },
      [getVersion],
    );

    const loadReportVersions = useCallback(
      async (preferredVersionId?: string) => {
        setIsLoadingVersions(true);
        setReportVersionError(null);
        try {
          const versions = await listVersions(entry.id);
          setReportVersions(versions);

          const defaultVersionId =
            preferredVersionId ??
            preferredVersionIdRef.current ??
            (selectedVersionId &&
            versions.some((version) => version.id === selectedVersionId)
              ? selectedVersionId
              : versions[0]?.id ?? null);

          if (defaultVersionId) {
            await loadVersionById(defaultVersionId);
            if (preferredVersionIdRef.current === defaultVersionId) {
              preferredVersionIdRef.current = null;
            }
            return;
          }

          preferredVersionIdRef.current = null;
          setSelectedVersionId(null);
          setSelectedVersionStatus(null);
          setSelectedVersionContent(draftNarrativeText);
          setDraftReportContent(draftNarrativeText);
          setIsDraftDirty(false);
        } catch (error) {
          console.error("Failed to load report versions:", error);
          setReportVersionError(
            t(
              "settings.history.reportVersionsLoadError",
              "Failed to load report versions.",
            ),
          );
        } finally {
          setIsLoadingVersions(false);
        }
      },
      [
        draftNarrativeText,
        entry.id,
        listVersions,
        loadVersionById,
        selectedVersionId,
        t,
      ],
    );

    useEffect(() => {
      setReportVersions([]);
      setSelectedVersionId(null);
      setSelectedVersionStatus(null);
      setSelectedVersionContent(draftNarrativeText);
      setDraftReportContent(draftNarrativeText);
      setIsDraftDirty(false);
      preferredVersionIdRef.current = null;
      setPassOnStatus(null);
      setPassOnUiState("idle");
      setReportVersionError(null);
      setHasAskedFollowUp(false);
      setHasCreatedDraft(false);
      setHasFinalizedReport(false);
    }, [entry.id, draftNarrativeText]);

    useEffect(() => {
      if (!isExpanded) {
        return;
      }

      void loadReportVersions();
    }, [isExpanded, loadReportVersions]);

    useEffect(() => {
      if (isExpanded || reportVersions.length > 0 || isLoadingVersions) {
        return;
      }

      let isDisposed = false;

      const loadCollapsedVersionSummaries = async () => {
        try {
          const versions = await listVersions(entry.id);
          if (isDisposed || versions.length === 0) {
            return;
          }

          setReportVersions((prev) => (prev.length > 0 ? prev : versions));
        } catch (error) {
          console.error("Failed to preload report version summaries:", error);
        }
      };

      void loadCollapsedVersionSummaries();

      return () => {
        isDisposed = true;
      };
    }, [entry.id, isExpanded, isLoadingVersions, listVersions, reportVersions.length]);

    useEffect(() => {
      if (!isExpanded) {
        return;
      }

      let unlistenPassOn: (() => void) | null = null;
      let unlistenVersions: (() => void) | null = null;

      const setupListeners = async () => {
        unlistenPassOn = await listen<{
          history_entry_id: number;
          status: PassOnStatus;
          final_version_id?: string | null;
        }>("pass-on-status-updated", (event) => {
          if (event.payload.history_entry_id !== entry.id) {
            return;
          }

          setPassOnStatus(event.payload.status);
          if (event.payload.status === "failed" || event.payload.status === "cancelled") {
            setPassOnUiState("idle");
          }
          if (event.payload.status === "sent") {
            setPassOnUiState("sent");
          }
        });

        unlistenVersions = await listen<{ history_entry_id: number }>(
          "report-versions-updated",
          (event) => {
            if (event.payload.history_entry_id !== entry.id) {
              return;
            }

            void loadReportVersions(preferredVersionIdRef.current ?? undefined);
          },
        );
      };

      void setupListeners();

      return () => {
        if (unlistenPassOn) {
          unlistenPassOn();
        }
        if (unlistenVersions) {
          unlistenVersions();
        }
      };
    }, [entry.id, isExpanded, loadReportVersions]);

    const handleCopyNarrative = () => {
      if (!hasVersionDraftContent) {
        return;
      }
      onCopyContent(activeDraftContent);
    };

    type PipelineNodeState = "idle" | "active" | "done";
    type PipelineNode = {
      key: string;
      label: string;
      state: PipelineNodeState;
    };

    const hasTranscript = displayTranscriptText.length > 0;
    const hasAnalyzeContext =
      qaItems.length > 0 ||
      Boolean(entry.qa_current_question) ||
      Boolean(threadDetail?.pending_questions?.length);
    const shouldShowInitialRewriteDraft =
      hasTranscript &&
      !hasSelectedVersion &&
      reportVersions.length === 0 &&
      canRegenerateNarrative;
    const shouldShowVersionSelector =
      reportVersions.length > 0 || hasDraftNarrative;
    const isAnalyzeActive = qaStatus === "captured" && !isManualIdleCaptured;
    const isAnalyzeDone =
      isManualIdleCaptured ||
      qaStatus === "needs_answer" ||
      qaStatus === "ready_for_final" ||
      qaStatus === "draft_ready" ||
      hasAnalyzeContext;
    const isDraftActive =
      isNarrativeGenerating ||
      isSavingDraft ||
      isFinalizingReport ||
      (autoAiPipelineEnabled &&
        qaStatus === "ready_for_final" &&
        !hasVersionDraftContent);
    const isDraftDone =
      qaStatus === "draft_ready" || hasVersionDraftContent || hasDraftNarrative;

    const hasDraftOrFinalVersion =
      reportVersions.length > 0 || hasVersionDraftContent || hasDraftNarrative;
    const hasDraftStageStarted = hasCreatedDraft || hasDraftOrFinalVersion;
    const hasFinalVersion =
      hasFinalizedReport ||
      latestFinalVersionId !== null ||
      selectedVersionStatus === "final";
    const hasPersistedReviewState =
      qaStatus === "needs_answer" ||
      qaStatus === "ready_for_final" ||
      qaStatus === "draft_ready" ||
      Boolean(entry.qa_current_question) ||
      qaItems.length > 0;
    const hasStartedReview =
      hasAskedFollowUp ||
      hasPersistedReviewState ||
      hasDraftStageStarted ||
      hasFinalVersion;

    const recordState: PipelineNodeState = hasStartedReview ? "done" : "active";
    const analyzeState: PipelineNodeState = hasDraftStageStarted || hasFinalVersion
      ? "done"
      : hasStartedReview
        ? "active"
        : "idle";
    const draftState: PipelineNodeState = hasFinalVersion
      ? "done"
      : hasDraftStageStarted
        ? "active"
        : "idle";

    const pipelineNodes: PipelineNode[] = [
      { key: "record", label: "Record", state: recordState },
      { key: "review", label: "Review", state: analyzeState },
      { key: "report", label: "Report", state: draftState },
    ];
    const hasActivePipelineNode =
      isAnalyzeActive ||
      isDraftActive ||
      isRegeneratingQuestions ||
      isRegeneratingNarrative ||
      isCleanupActive;

    const toPipelineGlyph = (state: PipelineNodeState) => {
      if (state === "done") {
        return "✓";
      }
      return state === "active" ? "●" : "○";
    };

    const handleCopyFullReport = () => {
      if (!hasVersionDraftContent) {
        return;
      }
      const sections: string[] = [];
      if (displayTranscriptText.length > 0) {
        sections.push(`TRANSCRIPT\n${displayTranscriptText}`);
      }
      if (qaItems.length > 0) {
        const qaText = qaItems
          .map((item) => {
            const answer =
              item.answer && item.answer.length > 0
                ? item.answer
                : notAnsweredLabel;
            return `Q: ${item.question}\nA: ${answer}`;
          })
          .join("\n\n");
        sections.push(`FOLLOW-UP Q&A\n${qaText}`);
      }
      sections.push(`DRAFT NARRATIVE\n${activeDraftContent}`);

      onCopyContent(sections.join("\n\n"));
    };

    const handleSelectVersion = async (
      event: React.ChangeEvent<HTMLSelectElement>,
    ) => {
      const versionId = event.target.value;
      if (!versionId || versionId === selectedVersionId) {
        return;
      }

      setReportVersionError(null);
      try {
        await loadVersionById(versionId);
      } catch (error) {
        console.error("Failed to load selected report version:", error);
        setReportVersionError(
          t(
            "settings.history.reportVersionLoadError",
            "Failed to load selected version.",
          ),
        );
      }
    };

    const handleSaveDraft = async () => {
      const content = draftReportContent.trim();
      if (!content || isSavingDraft) {
        return;
      }

      setHasCreatedDraft(true);
      setIsSavingDraft(true);
      setReportVersionError(null);
      try {
        const result = await createFromManual({
          historyEntryId: entry.id,
          content,
        });
        preferredVersionIdRef.current = result.version_id;
        await loadReportVersions(result.version_id);
      } catch (error) {
        console.error("Failed to save draft version:", error);
        setReportVersionError(
          t("settings.history.saveDraftError", "Failed to save draft."),
        );
      } finally {
        setIsSavingDraft(false);
      }
    };

    const handleMakeEditableCopy = async () => {
      if (isMakingEditableCopy) {
        return;
      }

      const sourceContent = selectedVersionContent.trim();
      if (!sourceContent) {
        return;
      }

      setHasCreatedDraft(true);
      setIsMakingEditableCopy(true);
      setReportVersionError(null);
      try {
        const result = await createFromManual({
          historyEntryId: entry.id,
          content: sourceContent,
        });
        preferredVersionIdRef.current = result.version_id;
        await loadReportVersions(result.version_id);
      } catch (error) {
        console.error("Failed to create editable copy:", error);
        setReportVersionError(
          t(
            "settings.history.makeEditableCopyError",
            "Failed to create editable copy.",
          ),
        );
      } finally {
        setIsMakingEditableCopy(false);
      }
    };

    const handleContinueFromThisDraft = async () => {
      if (!isOlderDraftSelected || isMakingEditableCopy) {
        return;
      }

      const sourceContent = selectedVersionContent.trim();
      if (!sourceContent) {
        return;
      }

      setHasCreatedDraft(true);
      setIsMakingEditableCopy(true);
      setReportVersionError(null);
      try {
        const result = await createFromManual({
          historyEntryId: entry.id,
          content: sourceContent,
        });
        preferredVersionIdRef.current = result.version_id;
        await loadReportVersions(result.version_id);
      } catch (error) {
        console.error("Failed to continue from draft:", error);
        setReportVersionError(
          t(
            "settings.history.continueFromDraftError",
            "Failed to continue from this draft.",
          ),
        );
      } finally {
        setIsMakingEditableCopy(false);
      }
    };

    const handleFinalizeReport = async () => {
      if (isSelectedFinal || isFinalizingReport) {
        return;
      }

      setHasCreatedDraft(true);
      setHasFinalizedReport(true);
      setIsFinalizingReport(true);
      setReportVersionError(null);
      try {
        let sourceVersionId = selectedVersionId;

        if (isDraftDirty || !sourceVersionId) {
          const content = draftReportContent.trim();
          if (!content) {
            return;
          }

          const saved = await createFromManual({
            historyEntryId: entry.id,
            content,
          });
          sourceVersionId = saved.version_id;
        }

        if (!sourceVersionId) {
          return;
        }

        const finalized = await finalizeVersion(sourceVersionId);
        preferredVersionIdRef.current = finalized.version_id;
        await loadReportVersions(finalized.version_id);
      } catch (error) {
        console.error("Failed to finalize report:", error);
        setHasFinalizedReport(false);
        setReportVersionError(
          t(
            "settings.history.finalizeReportError",
            "Failed to finalize report.",
          ),
        );
      } finally {
        setIsFinalizingReport(false);
      }
    };

    const handleSendPassOn = async () => {
      if (!sendTargetFinalVersionId || isSubmittingPassOn) {
        return;
      }

      if (passOnUiState === "sent") {
        return;
      }

      setIsSubmittingPassOn(true);
      setPassOnUiState("sending");
      setReportVersionError(null);
      try {
        const status = await submitPassOn({
          historyEntryId: entry.id,
          finalVersionId: sendTargetFinalVersionId,
        });
        setPassOnStatus(status);
        setPassOnUiState("sent");
      } catch (error) {
        console.error("Failed to send pass-on:", error);
        setPassOnUiState("idle");
        toast.error(
          t("settings.history.sendPassOnError", "Failed to send pass-on."),
        );
        setReportVersionError(
          t("settings.history.sendPassOnError", "Failed to send pass-on."),
        );
      } finally {
        setIsSubmittingPassOn(false);
      }
    };

    const handleRegenerateQuestions = async () => {
      if (!entry.qa_thread_id || isRegeneratingQuestions) {
        return;
      }

      setHasAskedFollowUp(true);
      setIsRegeneratingQuestions(true);
      setRegenerateError(null);
      try {
        await invoke("regenerate_qa_questions", {
          threadId: entry.qa_thread_id,
        });
      } catch (error) {
        console.error("Failed to regenerate questions:", error);
        setRegenerateError(
          t(
            "settings.history.moreQuestionsError",
            "Failed to generate more questions.",
          ),
        );
      } finally {
        setIsRegeneratingQuestions(false);
      }
    };

    const handleArmQuestion = useCallback((questionKey: string) => {
      if (!entry.qa_thread_id || !onArmQuestion) {
        return;
      }
      setArmedQuestionKey(questionKey);
      setTypedAnswerError(null);
      onArmQuestion(entry.qa_thread_id);
    }, [entry.qa_thread_id, onArmQuestion]);

    const handleSubmitTypedAnswer = useCallback(
      async (questionKey: string, pendingQuestionId?: number) => {
        if (!entry.qa_thread_id) {
          return;
        }

        const answer = (typedAnswersByQuestionKey[questionKey] ?? "").trim();
        if (!answer) {
          setTypedAnswerError(
            t("settings.history.answerRequired", "Please enter an answer."),
          );
          return;
        }

        setTypedAnswerError(null);
        setSubmittingQuestionKey(questionKey);

        try {
          if (isQuestionArmActive && armedQuestionKey === questionKey) {
            onCancelQuestionArm?.();
          }

          await invoke("submit_qa_text_answer", {
            threadId: entry.qa_thread_id,
            answer,
            pendingQuestionId,
          });

          setTypedAnswersByQuestionKey((prev) => ({
            ...prev,
            [questionKey]: "",
          }));
        } catch (error) {
          console.error("Failed to submit typed QA answer:", error);
          setTypedAnswerError(
            t(
              "settings.history.answerSubmitError",
              "Failed to submit answer. Please try again.",
            ),
          );
        } finally {
          setSubmittingQuestionKey(null);
        }
      },
      [
        armedQuestionKey,
        entry.qa_thread_id,
        isQuestionArmActive,
        onCancelQuestionArm,
        t,
        typedAnswersByQuestionKey,
      ],
    );

    useEffect(() => {
      if (!isQuestionArmActive) {
        setArmedQuestionKey(null);
      }
    }, [isQuestionArmActive]);

    useEffect(() => {
      setTypedAnswersByQuestionKey({});
      setTypedAnswerError(null);
      setSubmittingQuestionKey(null);
    }, [entry.id]);

    const handleRegenerateNarrative = async () => {
      if (!entry.qa_thread_id || isRegeneratingNarrative) {
        return;
      }

      setHasCreatedDraft(true);
      setIsRegeneratingNarrative(true);
      setRegenerateNarrativeError(null);
      try {
        const regenerateResult = await commands.regenerateQaNarrative(
          entry.qa_thread_id,
        );
        if (regenerateResult.status === "error") {
          throw new Error(regenerateResult.error);
        }

        const latestHistoryResult = await commands.getHistoryEntries();
        if (latestHistoryResult.status === "error") {
          throw new Error(latestHistoryResult.error);
        }

        const refreshedEntry = latestHistoryResult.data.find(
          (historyEntry) => historyEntry.id === entry.id,
        );
        const generatedNarrative = refreshedEntry?.draft_narrative?.trim() ?? "";
        if (generatedNarrative.length === 0) {
          return;
        }

        const newVersion = await createFromLlm({
          historyEntryId: entry.id,
          content: generatedNarrative,
          sourceType: "llm",
        });
        preferredVersionIdRef.current = newVersion.version_id;
        await loadReportVersions(newVersion.version_id);
      } catch (error) {
        console.error("Failed to regenerate narrative:", error);
        if (!hasDraftOrFinalVersion) {
          setHasCreatedDraft(false);
        }
        setRegenerateNarrativeError(
          t(
            "settings.history.regenerateNarrativeError",
            "Failed to regenerate narrative.",
          ),
        );
      } finally {
        setIsRegeneratingNarrative(false);
      }
    };

    const handleToggleExpanded = useCallback(() => {
      if (isExpanded) {
        onCollapse();
        return;
      }
      onSelect();
    }, [isExpanded, onCollapse, onSelect]);

    const handleCollapsedActivate = useCallback(() => {
      if (!isExpanded) {
        onSelect();
      }
    }, [isExpanded, onSelect]);

    const handleCollapsedKeyDown = useCallback(
      (event: React.KeyboardEvent<HTMLDivElement>) => {
        if (isExpanded) {
          return;
        }
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          onSelect();
        }
      },
      [isExpanded, onSelect],
    );

    useImperativeHandle(
      ref,
      () => ({
        copyNarrative: handleCopyNarrative,
        copyFullReport: handleCopyFullReport,
        regenerateNarrative: () => void handleRegenerateNarrative(),
        regenerateQuestions: () => void handleRegenerateQuestions(),
        deleteEntry: () => {
          const nextArmed = !isDeleteArmed;
          void handleDeleteEntry();
          return nextArmed;
        },
        getDeleteArmed: () => isDeleteArmed,
      }),
      [
        handleCopyNarrative,
        handleCopyFullReport,
        handleRegenerateNarrative,
        handleRegenerateQuestions,
        handleDeleteEntry,
        isDeleteArmed,
      ],
    );

    useEffect(() => {
      return () => {
        if (deleteArmTimer.current) {
          window.clearTimeout(deleteArmTimer.current);
        }
      };
    }, []);

    return (
      <div
        className={`group relative bg-background border rounded-lg overflow-hidden px-5 py-4 flex flex-col gap-4 transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/30 ${
          needsAttention ? "border-logo-primary/30" : "border-mid-gray/20"
        } ${
          isExpanded
            ? "border-mid-gray/40 shadow-[0_8px_22px_-18px_rgba(15,15,15,0.6)] ring-1 ring-mid-gray/20"
            : "cursor-pointer hover:bg-mid-gray/5 hover:border-mid-gray/40"
        }`}
        onClick={isExpanded ? undefined : handleCollapsedActivate}
        onKeyDown={isExpanded ? undefined : handleCollapsedKeyDown}
        role={isExpanded ? undefined : "button"}
        tabIndex={isExpanded ? undefined : 0}
      >
        {needsAttention ? (
          <div className="absolute left-0 top-3 bottom-3 w-0.5 bg-logo-primary/40" />
        ) : null}
        <button
          type="button"
          onClick={(event) => {
            event.stopPropagation();
            handleToggleExpanded();
          }}
          aria-expanded={isExpanded}
          className={`relative w-full flex justify-between items-start gap-4 text-left rounded-md px-1 py-2 -mx-1 -my-2 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/30 transition-colors ${
            isExpanded ? "hover:bg-mid-gray/5" : ""
          }`}
        >
          {hasActivePipelineNode ? (
            <span className="recordings-pipeline-header-sweep" aria-hidden />
          ) : null}
          <div className="flex flex-col items-start gap-1">
            <>
              {!isExpanded ? (
                <div className="flex items-start justify-between gap-3 w-full">
                  <div className="flex items-start gap-2 min-w-0">
                    {showStatusIndicators ? (
                      <>
                        <div
                          className={`w-2 h-2 rounded-full mt-1.5 ${getSyncStatusColor()}`}
                          title={getSyncStatusTitle()}
                        />
                      </>
                    ) : null}
                    <div className="min-w-0">
                      <p className="text-base font-semibold text-text/90 truncate">
                        {collapsedPrimaryTitle}
                      </p>
                      {hasGeneratedTitle ? (
                        <p className="text-xs text-text/60 mt-0.5 truncate">
                          {formattedDate}
                        </p>
                      ) : null}
                    </div>
                  </div>
                  <span
                    className={`text-[10px] font-semibold tracking-[0.2em] uppercase mt-0.5 shrink-0 ${
                      needsAttention ? "text-text/80" : "text-mid-gray/70"
                    }`}
                  >
                    {entryStateLabel}
                  </span>
                </div>
              ) : null}
              <div className="recordings-pipeline-wrap">
                <div
                  className="recordings-pipeline"
                  aria-label="Processing pipeline status"
                >
                  {pipelineNodes.map((node) => (
                    <div
                      key={node.key}
                      className="recordings-pipeline-node"
                      data-testid={`pipeline-node-${node.key}`}
                      data-state={node.state}
                    >
                      <span
                        className={`recordings-pipeline-led recordings-pipeline-led-${node.state}`}
                        aria-hidden
                      >
                        {toPipelineGlyph(node.state)}
                      </span>
                      <span className="recordings-pipeline-label">
                        {node.label}
                      </span>
                    </div>
                  ))}
                </div>
              </div>
              {!isExpanded && attentionSublabel ? (
                <span className="text-xs text-text/60">
                  {attentionSublabel}
                </span>
              ) : null}
            </>
          </div>
          <div className="ml-auto flex items-center text-xs font-medium text-text/60 self-start">
            {isExpanded ? (
              <ChevronUp width={14} height={14} className="opacity-100" />
            ) : (
              <ChevronRight
                width={14}
                height={14}
                className="opacity-0 transition-opacity duration-150 group-hover:opacity-100 group-focus-within:opacity-100"
              />
            )}
          </div>
        </button>
        {isExpanded ? (
          <div className="space-y-5">
            <section className="space-y-2 border-t border-mid-gray/20 pt-4">
              <div className="text-[11px] font-semibold tracking-[0.2em] text-text/50">
                {t("settings.history.transcriptLabel")}
              </div>
              <p className="recordings-transcript text-text/90 text-sm whitespace-pre-wrap select-text cursor-text">
                {displayTranscriptText.length > 0 ? displayTranscriptText : "--"}
              </p>
              <div className="pt-2">
                <AudioPlayer onLoadRequest={handleLoadAudio} className="w-full" />
              </div>
            </section>

            {qaItems.length > 0 || canRegenerateQuestions ? (
              <section className="space-y-2.5 border-t border-mid-gray/20 pt-4 text-text/85">
                <div className="flex items-center justify-between gap-3">
                  <div className="text-[10px] font-semibold tracking-[0.2em] text-mid-gray">
                    {t("settings.history.followUpLabel")}
                  </div>
                  {canRegenerateQuestions ? (
                    <Button
                      size="sm"
                      variant="secondary"
                      onClick={() => void handleRegenerateQuestions()}
                      disabled={isRegeneratingQuestions}
                    >
                      {isRegeneratingQuestions
                        ? t("settings.history.moreQuestionsLoading", "Generating...")
                        : t(
                            "settings.history.askFollowUpQuestions",
                            "Ask Follow-Up Questions",
                          )}
                    </Button>
                  ) : null}
                </div>
                {regenerateError ? (
                  <div className="text-xs text-red-300">{regenerateError}</div>
                ) : null}
                {qaItems.length > 0 ? (
                  <div className="space-y-1.5">
                    {qaItems.map((item, index) => (
                      (() => {
                        const questionKey = `${item.question}-${index}`;
                        const isRowArmed = isQuestionArmActive && armedQuestionKey === questionKey;
                        return (
                      <div
                        key={questionKey}
                        className="rounded-md border border-mid-gray/20 bg-mid-gray/3 px-3 py-2 space-y-1"
                      >
                        {item.status ? (
                          <div className="text-[10px] font-semibold tracking-[0.2em] uppercase text-mid-gray">
                            {item.status === "answered"
                              ? t("settings.history.answeredLabel", "Answered")
                              : t("settings.history.pendingLabel", "Pending")}
                          </div>
                        ) : null}
                        <div className="text-sm text-text/90">
                          <span className="text-mid-gray font-semibold tracking-[0.08em]">
                            {t("settings.history.questionPrefix")}
                          </span>{" "}
                          {item.question}
                        </div>
                        <div className="text-sm text-text/80">
                          <span className="text-mid-gray font-semibold tracking-[0.08em]">
                            {t("settings.history.answerPrefix")}
                          </span>{" "}
                          {item.answer && item.answer.length > 0 ? (
                            item.answer
                          ) : (
                            <span className="text-text/50">
                              {notAnsweredLabel}
                            </span>
                          )}
                        </div>
                        <div className="pt-1 space-y-2">
                          {isRowArmed ? (
                            <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
                              <input
                                type="text"
                                value={typedAnswersByQuestionKey[questionKey] ?? ""}
                                onChange={(event) => {
                                  const value = event.target.value;
                                  setTypedAnswersByQuestionKey((prev) => ({
                                    ...prev,
                                    [questionKey]: value,
                                  }));
                                  if (typedAnswerError) {
                                    setTypedAnswerError(null);
                                  }
                                }}
                                onKeyDown={(event) => {
                                  if (event.key === "Enter") {
                                    event.preventDefault();
                                    void handleSubmitTypedAnswer(
                                      questionKey,
                                      item.pendingQuestionId,
                                    );
                                  }
                                }}
                                placeholder={t(
                                  "settings.history.typeAnswerPlaceholder",
                                  "Type your answer",
                                )}
                                className="w-full rounded-md border border-mid-gray/20 bg-mid-gray/3 px-3 py-2 text-sm text-text/90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/30"
                                disabled={submittingQuestionKey === questionKey}
                              />
                              <Button
                                size="sm"
                                onClick={() =>
                                  void handleSubmitTypedAnswer(
                                    questionKey,
                                    item.pendingQuestionId,
                                  )
                                }
                                disabled={
                                  submittingQuestionKey === questionKey ||
                                  (typedAnswersByQuestionKey[questionKey] ?? "")
                                    .trim()
                                    .length === 0
                                }
                                className="whitespace-nowrap"
                              >
                                {submittingQuestionKey === questionKey
                                  ? t(
                                      "settings.history.confirmingAnswer",
                                      "Confirming...",
                                    )
                                  : t("settings.history.confirmAnswer", "Confirm")}
                              </Button>
                            </div>
                          ) : null}
                          <div className="flex flex-wrap items-center gap-2">
                            <Button
                              size="sm"
                              variant="secondary"
                              onClick={() => handleArmQuestion(questionKey)}
                              disabled={
                                !entry.qa_thread_id ||
                                isRecordingActive ||
                                isQuestionArmActive
                              }
                            >
                              {isRowArmed
                                ? t(
                                    "settings.history.waitingForHotkey",
                                    "Waiting for hotkey...",
                                  )
                                : t("settings.history.answerQuestion", "Answer Question")}
                            </Button>
                            {isRowArmed ? (
                              <Button
                                size="sm"
                                variant="ghost"
                                onClick={onCancelQuestionArm}
                                className="text-text/70 hover:text-text"
                              >
                                {t("settings.history.cancel", "Cancel")}
                              </Button>
                            ) : null}
                          </div>
                        </div>
                        {isRowArmed && answerHotkeyInstruction ? (
                          <div className="text-xs text-text/60">
                            {answerHotkeyInstruction}
                          </div>
                        ) : null}
                        {isRowArmed && typedAnswerError ? (
                          <div className="text-xs text-red-300">{typedAnswerError}</div>
                        ) : null}
                        {isRowArmed && questionArmError ? (
                          <div className="text-xs text-red-300">{questionArmError}</div>
                        ) : null}
                      </div>
                        );
                      })()
                    ))}
                  </div>
                ) : null}
                {showAiError ? (
                  <div className="rounded-md border border-red-500/40 bg-red-500/10 p-3 text-xs text-red-200">
                    {entry.qa_last_error}
                  </div>
                ) : null}
              </section>
            ) : null}

            <section className="space-y-3 border-t border-mid-gray/20 pt-4">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="text-[11px] font-semibold tracking-[0.2em] text-mid-gray">
                  {isSelectedFinal
                    ? t("settings.history.finalReportLabel", "Final Report")
                    : t("settings.history.draftReportLabel")}
                </div>
                {shouldShowVersionSelector ? (
                  <div className="flex items-center gap-2">
                    <label
                      htmlFor={`report-version-${entry.id}`}
                      className="text-[10px] font-semibold tracking-[0.2em] text-mid-gray"
                    >
                      {t("settings.history.viewVersions")}
                    </label>
                    <select
                      id={`report-version-${entry.id}`}
                      className="rounded border border-mid-gray/30 bg-background px-2 py-1 text-xs text-text/85"
                      value={selectedVersionId ?? ""}
                      onChange={(event) => void handleSelectVersion(event)}
                      disabled={isLoadingVersions || reportVersions.length === 0}
                    >
                      {reportVersions.length === 0 ? (
                        <option value="">{t("settings.history.draftReportLabel")}</option>
                      ) : (
                        reportVersions.map((version) => (
                          <option key={version.id} value={version.id}>
                            {`Version ${version.version_number} (${ 
                              version.status === "final"
                                ? version.id === latestFinalVersionId
                                  ? t("settings.history.finalTag", "Final")
                                  : t(
                                      "settings.history.previousFinalTag",
                                      "Previous Final",
                                    )
                                : version.id === currentDraft?.id
                                  ? t(
                                      "settings.history.currentDraftTag",
                                      "Current Draft",
                                    )
                                  : t("settings.history.draftTag", "Draft")
                            })`}
                          </option>
                        ))
                      )}
                    </select>
                  </div>
                ) : null}
              </div>
              {reportVersionError ? (
                <div className="text-xs text-red-300">{reportVersionError}</div>
              ) : null}
              <textarea
                value={draftReportContent}
                onChange={(event) => {
                  const nextContent = event.target.value;
                  setDraftReportContent(nextContent);
                  setIsDraftDirty(
                    nextContent.trim() !== selectedVersionContent.trim(),
                  );
                }}
                readOnly={isSelectedFinal || isOlderDraftSelected}
                rows={8}
                className="w-full rounded-md border border-mid-gray/20 bg-mid-gray/3 px-3 py-2 text-sm text-text/90 whitespace-pre-wrap focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-logo-primary/30"
              />
              {isSelectedFinal ? (
                <div className="text-xs text-text/60">
                  {t(
                    "settings.history.finalVersionReadOnly",
                    "Final versions are read-only.",
                  )}
                </div>
              ) : null}
              {isOlderDraftSelected ? (
                <div className="text-xs text-text/60">
                  {t(
                    "settings.history.olderDraftReadOnlyHelper",
                    "Viewing an earlier draft. Continue from this draft to make changes.",
                  )}
                </div>
              ) : null}
              <div className="flex flex-wrap items-center gap-2">
                {shouldShowInitialRewriteDraft ? (
                  <Button
                    size="sm"
                    variant="secondary"
                    onClick={() => void handleRegenerateNarrative()}
                    disabled={isRegeneratingNarrative || isLoadingVersions}
                  >
                    {isRegeneratingNarrative
                      ? t(
                          "settings.history.regenerateNarrativeLoading",
                          "Regenerating...",
                        )
                      : t("settings.history.createDraft", "Create Draft")}
                  </Button>
                ) : null}
                {isCurrentDraftSelected ? (
                  <>
                    <Button
                      size="sm"
                      variant="secondary"
                      onClick={() => void handleFinalizeReport()}
                      disabled={
                        isFinalizingReport ||
                        isSavingDraft ||
                        draftReportContent.trim().length === 0 ||
                        isSaveDraftEnabled
                      }
                    >
                      {isFinalizingReport
                        ? t("settings.history.finalizing", "Finalizing...")
                        : t("settings.history.finalizeReport")}
                    </Button>
                    {canRegenerateNarrative ? (
                      <Button
                        size="sm"
                        variant="secondary"
                        onClick={() => void handleRegenerateNarrative()}
                        disabled={isRegeneratingNarrative || isSaveDraftEnabled}
                      >
                        {isRegeneratingNarrative
                          ? t(
                              "settings.history.regenerateNarrativeLoading",
                              "Regenerating...",
                            )
                          : t("settings.history.updateDraft", "Update Draft")}
                      </Button>
                    ) : null}
                    <Button
                      size="sm"
                      className="ml-auto"
                      onClick={() => void handleSaveDraft()}
                      disabled={!isSaveDraftEnabled}
                    >
                      {isSavingDraft
                        ? t("settings.history.saving", "Saving...")
                        : t("settings.history.saveDraft")}
                    </Button>
                  </>
                ) : null}
                {isOlderDraftSelected ? (
                  <>
                    <Button
                      size="sm"
                      title={t(
                        "settings.history.onlyCurrentDraftEditable",
                        "Only the current draft can be edited.",
                      )}
                      disabled={true}
                    >
                      {t("settings.history.saveDraft")}
                    </Button>
                    <Button
                      size="sm"
                      variant="secondary"
                      title={t(
                        "settings.history.onlyCurrentDraftEditable",
                        "Only the current draft can be edited.",
                      )}
                      disabled={true}
                    >
                      {t("settings.history.finalizeReport")}
                    </Button>
                    <Button
                      size="sm"
                      variant="secondary"
                      className="ml-auto"
                      onClick={() => void handleContinueFromThisDraft()}
                      disabled={isMakingEditableCopy}
                    >
                      {isMakingEditableCopy
                        ? t("settings.history.saving", "Saving...")
                        : t(
                            "settings.history.continueFromThisDraft",
                            "Continue From This Draft",
                          )}
                    </Button>
                  </>
                ) : null}
                {isSelectedFinal ? (
                  <Button
                    size="sm"
                    variant="secondary"
                    onClick={() => void handleMakeEditableCopy()}
                    disabled={
                      isMakingEditableCopy ||
                      isSavingDraft ||
                      isFinalizingReport ||
                      !hasSelectedVersion
                    }
                  >
                    {t("settings.history.makeEditableCopy", "Start New Draft")}
                  </Button>
                ) : null}
                {isSelectedFinal && canRegenerateNarrative ? (
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => void handleRegenerateNarrative()}
                    disabled={isRegeneratingNarrative}
                    className="text-text/70"
                  >
                    {isRegeneratingNarrative
                      ? t(
                          "settings.history.regenerateNarrativeLoading",
                          "Regenerating...",
                        )
                      : t("settings.history.updateDraft", "Update Draft")}
                  </Button>
                ) : null}
                {isSelectedFinal ? (
                  <Button
                    size="sm"
                    className="ml-auto"
                    data-testid={`send-pass-on-${entry.id}`}
                    onClick={() => void handleSendPassOn()}
                    disabled={
                      isSubmittingPassOn ||
                      passOnUiState === "sending" ||
                      passOnUiState === "sent" ||
                      passOnStatus === "queued" ||
                      !sendTargetFinalVersionId
                    }
                  >
                    {passOnUiState === "sending"
                      ? t("settings.history.sending", "Sending...")
                      : passOnUiState === "sent"
                        ? t("settings.history.passOnSent", "Pass-On Sent")
                        : t("settings.history.sendPassOn")}
                  </Button>
                ) : null}
                {passOnUiState === "sent" ? (
                  <span
                    data-testid={`pass-on-status-${entry.id}`}
                    className="text-xs text-text/60 uppercase tracking-[0.12em]"
                  >
                    {t("settings.history.passOnSent", "Pass-On Sent")}
                  </span>
                ) : null}
              </div>
            </section>
          </div>
        ) : (
          <div>
            <p className="recordings-transcript-clamp text-text/90 text-sm whitespace-pre-wrap cursor-pointer">
              {displayTranscriptText.length > 0 ? displayTranscriptText : "--"}
            </p>
          </div>
        )}
      </div>
    );
  },
);

HistoryEntryComponent.displayName = "HistoryEntryComponent";
