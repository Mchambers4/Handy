import React, {
  useState,
  useEffect,
  useCallback,
  useRef,
  useMemo,
  useImperativeHandle,
} from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { toast } from "sonner";
import {
  commands,
  type HistoryEntry,
  type PassOnStatus,
  type QaThreadDetail,
  type ReportVersionSummary,
} from "@/bindings";
import { formatDateTime } from "@/utils/dateFormat";
import { useSettings } from "@/hooks/useSettings";
import { useReportVersions } from "@/hooks/useReportVersions";
import { HistoryEntryFollowUpPanel } from "./HistoryEntryFollowUpPanel";
import { HistoryEntryHeader } from "./HistoryEntryHeader";
import { HistoryEntryReportPanel } from "./HistoryEntryReportPanel";
import { HistoryEntryTranscriptSection } from "./HistoryEntryTranscriptSection";
import { extractTranscriptText, parseQaPairs } from "./historyQaText";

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
    const [reportVersions, setReportVersions] = useState<
      ReportVersionSummary[]
    >([]);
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
    const [armedQuestionKey, setArmedQuestionKey] = useState<string | null>(
      null,
    );
    const [typedAnswersByQuestionKey, setTypedAnswersByQuestionKey] = useState<
      Record<string, string>
    >({});
    const [submittingQuestionKey, setSubmittingQuestionKey] = useState<
      string | null
    >(null);
    const [typedAnswerError, setTypedAnswerError] = useState<string | null>(
      null,
    );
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
    const collapsedPrimaryTitle = hasGeneratedTitle
      ? entryTitle
      : formattedDate;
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
    const isFinalizing = isRegeneratingQuestions || isAutoFinalizingState;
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

    const showAiError = Boolean(
      entry.qa_status === "error" && entry.qa_last_error,
    );

    const syncStatusColorClass = getSyncStatusColor();
    const syncStatusTitle = getSyncStatusTitle();

    const qaPairs = useMemo(
      () => parseQaPairs(entry.transcription_text),
      [entry.transcription_text],
    );

    const transcriptText = useMemo(
      () => extractTranscriptText(entry.transcription_text, qaPairs.length),
      [entry.transcription_text, qaPairs.length],
    );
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
    const sendTargetFinalVersionId = isSelectedFinal ? selectedVersionId : null;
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
              : (versions[0]?.id ?? null));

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
    }, [
      entry.id,
      isExpanded,
      isLoadingVersions,
      listVersions,
      reportVersions.length,
    ]);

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
          if (
            event.payload.status === "failed" ||
            event.payload.status === "cancelled"
          ) {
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
    const isDraftActive =
      isNarrativeGenerating ||
      isSavingDraft ||
      isFinalizingReport ||
      (autoAiPipelineEnabled &&
        qaStatus === "ready_for_final" &&
        !hasVersionDraftContent);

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

    const recordState = hasStartedReview ? "done" : "active";
    const analyzeState =
      hasDraftStageStarted || hasFinalVersion
        ? "done"
        : hasStartedReview
          ? "active"
          : "idle";
    const draftState = hasFinalVersion
      ? "done"
      : hasDraftStageStarted
        ? "active"
        : "idle";

    const pipelineNodes = [
      { key: "record", label: "Record", state: recordState },
      { key: "review", label: "Review", state: analyzeState },
      { key: "report", label: "Report", state: draftState },
    ] as const;
    const hasActivePipelineNode =
      isAnalyzeActive ||
      isDraftActive ||
      isRegeneratingQuestions ||
      isRegeneratingNarrative ||
      isCleanupActive;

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

    const handleArmQuestion = useCallback(
      (questionKey: string) => {
        if (!entry.qa_thread_id || !onArmQuestion) {
          return;
        }
        setArmedQuestionKey(questionKey);
        setTypedAnswerError(null);
        onArmQuestion(entry.qa_thread_id);
      },
      [entry.qa_thread_id, onArmQuestion],
    );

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

    const handleTypedAnswerChange = useCallback(
      (questionKey: string, value: string) => {
        setTypedAnswersByQuestionKey((prev) => ({
          ...prev,
          [questionKey]: value,
        }));
        if (typedAnswerError) {
          setTypedAnswerError(null);
        }
      },
      [typedAnswerError],
    );

    const handleTypedAnswerSubmit = useCallback(
      (questionKey: string, pendingQuestionId?: number) => {
        void handleSubmitTypedAnswer(questionKey, pendingQuestionId);
      },
      [handleSubmitTypedAnswer],
    );

    const handleDraftReportContentChange = useCallback(
      (nextContent: string) => {
        setDraftReportContent(nextContent);
        setIsDraftDirty(nextContent.trim() !== selectedVersionContent.trim());
      },
      [selectedVersionContent],
    );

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
        const generatedNarrative =
          refreshedEntry?.draft_narrative?.trim() ?? "";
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
        <HistoryEntryHeader
          isExpanded={isExpanded}
          needsAttention={needsAttention}
          showStatusIndicators={showStatusIndicators}
          syncStatusColorClass={syncStatusColorClass}
          syncStatusTitle={syncStatusTitle}
          collapsedPrimaryTitle={collapsedPrimaryTitle}
          hasGeneratedTitle={hasGeneratedTitle}
          formattedDate={formattedDate}
          entryStateLabel={entryStateLabel}
          hasActivePipelineNode={hasActivePipelineNode}
          pipelineNodes={[...pipelineNodes]}
          attentionSublabel={attentionSublabel}
          onToggleExpanded={handleToggleExpanded}
        />
        {isExpanded ? (
          <div className="space-y-5">
            <HistoryEntryTranscriptSection
              displayTranscriptText={displayTranscriptText}
              onLoadAudio={handleLoadAudio}
            />

            <HistoryEntryFollowUpPanel
              qaItems={qaItems}
              canRegenerateQuestions={canRegenerateQuestions}
              isRegeneratingQuestions={isRegeneratingQuestions}
              onRegenerateQuestions={() => void handleRegenerateQuestions()}
              regenerateError={regenerateError}
              showAiError={
                entry.qa_status === "error" && Boolean(entry.qa_last_error)
              }
              qaLastError={entry.qa_last_error}
              isQuestionArmActive={isQuestionArmActive}
              armedQuestionKey={armedQuestionKey}
              typedAnswersByQuestionKey={typedAnswersByQuestionKey}
              onTypedAnswerChange={handleTypedAnswerChange}
              onSubmitTypedAnswer={handleTypedAnswerSubmit}
              submittingQuestionKey={submittingQuestionKey}
              hasQaThread={Boolean(entry.qa_thread_id)}
              isRecordingActive={isRecordingActive}
              onArmQuestion={handleArmQuestion}
              onCancelQuestionArm={onCancelQuestionArm}
              answerHotkeyInstruction={answerHotkeyInstruction}
              typedAnswerError={typedAnswerError}
              questionArmError={questionArmError}
              notAnsweredLabel={notAnsweredLabel}
            />

            <HistoryEntryReportPanel
              entryId={entry.id}
              isSelectedFinal={isSelectedFinal}
              shouldShowVersionSelector={shouldShowVersionSelector}
              selectedVersionId={selectedVersionId}
              isLoadingVersions={isLoadingVersions}
              reportVersions={reportVersions}
              latestFinalVersionId={latestFinalVersionId}
              currentDraftId={currentDraft?.id ?? null}
              reportVersionError={reportVersionError}
              draftReportContent={draftReportContent}
              isOlderDraftSelected={isOlderDraftSelected}
              isCurrentDraftSelected={isCurrentDraftSelected}
              shouldShowInitialRewriteDraft={shouldShowInitialRewriteDraft}
              isRegeneratingNarrative={isRegeneratingNarrative}
              isSaveDraftEnabled={isSaveDraftEnabled}
              isSavingDraft={isSavingDraft}
              isFinalizingReport={isFinalizingReport}
              canRegenerateNarrative={canRegenerateNarrative}
              isMakingEditableCopy={isMakingEditableCopy}
              hasSelectedVersion={hasSelectedVersion}
              isSubmittingPassOn={isSubmittingPassOn}
              passOnUiState={passOnUiState}
              passOnStatus={passOnStatus}
              sendTargetFinalVersionId={sendTargetFinalVersionId}
              onSelectVersion={(event) => void handleSelectVersion(event)}
              onDraftReportContentChange={handleDraftReportContentChange}
              onRegenerateNarrative={() => void handleRegenerateNarrative()}
              onFinalizeReport={() => void handleFinalizeReport()}
              onSaveDraft={() => void handleSaveDraft()}
              onContinueFromThisDraft={() => void handleContinueFromThisDraft()}
              onMakeEditableCopy={() => void handleMakeEditableCopy()}
              onSendPassOn={() => void handleSendPassOn()}
            />
            {regenerateNarrativeError ? (
              <p className="text-xs text-red-500">{regenerateNarrativeError}</p>
            ) : null}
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
