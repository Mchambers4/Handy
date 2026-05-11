import React from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../../ui/Button";

interface FollowUpQaItem {
  pendingQuestionId?: number;
  question: string;
  answer: string | null;
  status?: string;
}

interface HistoryEntryFollowUpPanelProps {
  qaItems: FollowUpQaItem[];
  canRegenerateQuestions: boolean;
  isRegeneratingQuestions: boolean;
  onRegenerateQuestions: () => void;
  regenerateError: string | null;
  showAiError: boolean;
  qaLastError?: string | null;
  isQuestionArmActive: boolean;
  armedQuestionKey: string | null;
  typedAnswersByQuestionKey: Record<string, string>;
  onTypedAnswerChange: (questionKey: string, value: string) => void;
  onSubmitTypedAnswer: (
    questionKey: string,
    pendingQuestionId?: number,
  ) => void;
  submittingQuestionKey: string | null;
  hasQaThread: boolean;
  isRecordingActive: boolean;
  onArmQuestion: (questionKey: string) => void;
  onCancelQuestionArm?: () => void;
  answerHotkeyInstruction?: string;
  typedAnswerError: string | null;
  questionArmError?: string | null;
  notAnsweredLabel: string;
}

export const HistoryEntryFollowUpPanel: React.FC<
  HistoryEntryFollowUpPanelProps
> = ({
  qaItems,
  canRegenerateQuestions,
  isRegeneratingQuestions,
  onRegenerateQuestions,
  regenerateError,
  showAiError,
  qaLastError,
  isQuestionArmActive,
  armedQuestionKey,
  typedAnswersByQuestionKey,
  onTypedAnswerChange,
  onSubmitTypedAnswer,
  submittingQuestionKey,
  hasQaThread,
  isRecordingActive,
  onArmQuestion,
  onCancelQuestionArm,
  answerHotkeyInstruction,
  typedAnswerError,
  questionArmError,
  notAnsweredLabel,
}) => {
  const { t } = useTranslation();

  if (!(qaItems.length > 0 || canRegenerateQuestions)) {
    return null;
  }

  return (
    <section className="space-y-2.5 border-t border-mid-gray/20 pt-4 text-text/85">
      <div className="flex items-center justify-between gap-3">
        <div className="text-[10px] font-semibold tracking-[0.2em] text-mid-gray">
          {t("settings.history.followUpLabel")}
        </div>
        {canRegenerateQuestions ? (
          <Button
            size="sm"
            variant="secondary"
            onClick={onRegenerateQuestions}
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
          {qaItems.map((item, index) => {
            const questionKey = `${item.question}-${index}`;
            const isRowArmed =
              isQuestionArmActive && armedQuestionKey === questionKey;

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
                    <span className="text-text/50">{notAnsweredLabel}</span>
                  )}
                </div>
                <div className="pt-1 space-y-2">
                  {isRowArmed ? (
                    <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
                      <input
                        type="text"
                        value={typedAnswersByQuestionKey[questionKey] ?? ""}
                        onChange={(event) =>
                          onTypedAnswerChange(questionKey, event.target.value)
                        }
                        onKeyDown={(event) => {
                          if (event.key === "Enter") {
                            event.preventDefault();
                            onSubmitTypedAnswer(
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
                          onSubmitTypedAnswer(
                            questionKey,
                            item.pendingQuestionId,
                          )
                        }
                        disabled={
                          submittingQuestionKey === questionKey ||
                          (typedAnswersByQuestionKey[questionKey] ?? "").trim()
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
                      onClick={() => onArmQuestion(questionKey)}
                      disabled={
                        !hasQaThread || isRecordingActive || isQuestionArmActive
                      }
                    >
                      {isRowArmed
                        ? t(
                            "settings.history.waitingForHotkey",
                            "Waiting for hotkey...",
                          )
                        : t(
                            "settings.history.answerQuestion",
                            "Answer Question",
                          )}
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
          })}
        </div>
      ) : null}
      {showAiError ? (
        <div className="rounded-md border border-red-500/40 bg-red-500/10 p-3 text-xs text-red-200">
          {qaLastError}
        </div>
      ) : null}
    </section>
  );
};
