import React from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../../ui/Button";
import type { HistoryEntry } from "@/bindings";

interface HistoryHeroSectionProps {
  selectedEntry: HistoryEntry | null;
  activeIncidentLabel: string | null;
  isInterviewMode: boolean;
  followUpAvailableCount: number;
  needsAttentionLabel: string;
  readyForReviewLabel: string;
  appendHotkeyInstruction: string;
  answerHotkeyInstruction: string;
  hasHeroNarrative: boolean;
  copyIndicator: "narrative" | "report" | null;
  onCopyNarrative: () => void;
  onCopyFullReport: () => void;
  moreMenuRef: React.Ref<HTMLDivElement>;
  moreMenuButtonRef: React.Ref<HTMLButtonElement>;
  isMoreMenuOpen: boolean;
  onToggleMoreMenu: () => void;
  moreMenuId: string;
  moreMenuButtonIcon: string;
  onMoreMenuKeyDown: (event: React.KeyboardEvent<HTMLDivElement>) => void;
  onMoreMenuButtonKeyDown: (
    event: React.KeyboardEvent<HTMLButtonElement>,
  ) => void;
  registerMoreMenuItem: (
    index: number,
  ) => (node: HTMLButtonElement | null) => void;
  isHeroDeleteArmed: boolean;
  onSelectDelete: () => void;
  deleteMenuLabel: string;
  questionNumber: number | null;
  totalQuestionCount: number;
  currentQuestionText: string | null;
  heroTypedAnswer: string;
  onHeroTypedAnswerChange: (value: string) => void;
  onHeroTypedAnswerSubmit: () => void;
  isSubmittingHeroTypedAnswer: boolean;
  isHeroArmed: boolean;
  onAnswerNextQuestion: () => void;
  onCancelHeroArm: () => void;
  onExitInterviewMode: () => void;
  heroTypedAnswerError: string | null;
  heroRecordError: string | null;
  needsAttentionCount: number;
  showReadyHero: boolean;
}

export const HistoryHeroSection: React.FC<HistoryHeroSectionProps> = ({
  selectedEntry,
  activeIncidentLabel,
  isInterviewMode,
  followUpAvailableCount,
  needsAttentionLabel,
  readyForReviewLabel,
  appendHotkeyInstruction,
  answerHotkeyInstruction,
  hasHeroNarrative,
  copyIndicator,
  onCopyNarrative,
  onCopyFullReport,
  moreMenuRef,
  moreMenuButtonRef,
  isMoreMenuOpen,
  onToggleMoreMenu,
  moreMenuId,
  moreMenuButtonIcon,
  onMoreMenuKeyDown,
  onMoreMenuButtonKeyDown,
  registerMoreMenuItem,
  isHeroDeleteArmed,
  onSelectDelete,
  deleteMenuLabel,
  questionNumber,
  totalQuestionCount,
  currentQuestionText,
  heroTypedAnswer,
  onHeroTypedAnswerChange,
  onHeroTypedAnswerSubmit,
  isSubmittingHeroTypedAnswer,
  isHeroArmed,
  onAnswerNextQuestion,
  onCancelHeroArm,
  onExitInterviewMode,
  heroTypedAnswerError,
  heroRecordError,
  needsAttentionCount,
  showReadyHero,
}) => {
  const { t } = useTranslation();

  if (selectedEntry) {
    return (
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
                onClick={onCopyNarrative}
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
                onClick={onCopyFullReport}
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
                  onClick={onToggleMoreMenu}
                  onKeyDown={onMoreMenuButtonKeyDown}
                >
                  <span aria-hidden="true">{moreMenuButtonIcon}</span>
                </button>
                {isMoreMenuOpen ? (
                  <div
                    id={moreMenuId}
                    role="menu"
                    aria-orientation="vertical"
                    className="absolute right-0 top-full z-50 mt-2 w-56 rounded-md border border-mid-gray/30 bg-background shadow-lg"
                    onKeyDown={onMoreMenuKeyDown}
                  >
                    <button
                      type="button"
                      role="menuitem"
                      ref={registerMoreMenuItem(0)}
                      onClick={onSelectDelete}
                      className={`w-full px-3 py-2 text-left text-sm transition-colors ${
                        isHeroDeleteArmed
                          ? "text-red-100 bg-red-500/15 border border-red-400/60"
                          : "text-red-200 hover:bg-red-500/10"
                      }`}
                    >
                      {deleteMenuLabel}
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
                    onChange={(event) =>
                      onHeroTypedAnswerChange(event.target.value)
                    }
                    onKeyDown={(event) => {
                      if (event.key === "Enter") {
                        event.preventDefault();
                        onHeroTypedAnswerSubmit();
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
                    onClick={onHeroTypedAnswerSubmit}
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
                  <Button onClick={onAnswerNextQuestion} disabled={isHeroArmed}>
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
                      onClick={onCancelHeroArm}
                      className="text-text/70 hover:text-text"
                    >
                      {t("settings.history.cancel", "Cancel")}
                    </Button>
                  ) : null}
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={onExitInterviewMode}
                    className="text-text/70 hover:text-text"
                  >
                    {t("settings.history.exitQuestions", "Exit questions")}
                  </Button>
                </div>
                <div className="mt-2 text-xs text-text/60">
                  {answerHotkeyInstruction}
                </div>
                {heroTypedAnswerError ? (
                  <div className="text-xs text-red-300">
                    {heroTypedAnswerError}
                  </div>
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
    );
  }

  if (needsAttentionCount > 0) {
    return (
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
    );
  }

  if (showReadyHero) {
    return (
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
    );
  }

  return null;
};
