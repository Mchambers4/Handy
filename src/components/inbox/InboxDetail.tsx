import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/Button";
import { commands } from "@/bindings";
import type { QaThreadDetail } from "@/lib/types";

interface InboxDetailProps {
  threadId: string;
}

const formatStatus = (status: string) => status.split("_").join(" ");

const InboxDetail: React.FC<InboxDetailProps> = ({ threadId }) => {
  const { t } = useTranslation();
  const [thread, setThread] = useState<QaThreadDetail | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [isRecording, setIsRecording] = useState(false);
  const [isRetrying, setIsRetrying] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadThread = async () => {
    setIsLoading(true);
    const result = await commands.getQaThread(threadId);
    if (result.status === "ok") {
      setThread(result.data);
      setError(null);
    } else {
      setError(result.error ?? "Failed to load thread");
    }
    setIsLoading(false);
  };

  useEffect(() => {
    void loadThread();
  }, [threadId]);

  const handleRecord = async () => {
    const result = await commands.startQaAnswerRecording(threadId);
    if (result.status === "ok") {
      setIsRecording(result.data.recording);
      setError(null);
    } else {
      setError(result.error ?? "Failed to start recording");
    }
  };

  const handleRerun = async () => {
    if (isRetrying) {
      return;
    }

    setIsRetrying(true);
    const result = await commands.rerunQaThread(threadId);
    if (result.status === "ok") {
      setError(null);
      await loadThread();
    } else {
      setError(result.error ?? "Failed to rerun prompt");
    }
    setIsRetrying(false);
  };

  if (isLoading) {
    return (
      <div className="flex-1 rounded-lg border border-mid-gray/20 p-4">
        <div className="text-sm text-text/60">{t("inbox.loading")}</div>
      </div>
    );
  }

  if (!thread) {
    return (
      <div className="flex-1 rounded-lg border border-mid-gray/20 p-4">
        <div className="text-sm text-text/60">
          {error ?? t("inbox.selectPrompt")}
        </div>
      </div>
    );
  }

  return (
    <div className="flex-1 rounded-lg border border-mid-gray/20 p-4 space-y-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <div className="text-xs uppercase tracking-wide text-mid-gray">
            {t("inbox.statusLabel")}
          </div>
          <div className="text-sm font-medium text-text">
            {formatStatus(thread.status)}
          </div>
        </div>
        {thread.status === "needs_answer" ? (
          <Button onClick={handleRecord} size="sm">
            {isRecording ? t("inbox.recording") : t("inbox.recordAnswer")}
          </Button>
        ) : null}
        {thread.status === "captured" || thread.status === "error" ? (
          <Button onClick={handleRerun} size="sm" variant="secondary">
            {t("inbox.rerunPrompt")}
          </Button>
        ) : null}
      </div>

      {thread.current_question ? (
        <div className="rounded-md bg-mid-gray/10 p-3 text-sm text-text">
          {thread.current_question}
        </div>
      ) : null}

      {thread.pending_questions.length > 0 ? (
        <div className="space-y-2">
          <div className="text-xs uppercase tracking-wide text-mid-gray">
            {t("inbox.pendingQuestions", "Pending questions")}
          </div>
          <div className="space-y-2">
            {thread.pending_questions.map((pending) => (
              <div
                key={pending.id}
                className="rounded-md border border-mid-gray/20 bg-mid-gray/5 px-3 py-2 text-sm text-text"
              >
                <div className="text-xs text-mid-gray uppercase tracking-wide">
                  {pending.status === "answered"
                    ? t("inbox.answered", "Answered")
                    : t("inbox.unanswered", "Unanswered")}
                </div>
                <div>{pending.question}</div>
              </div>
            ))}
          </div>
        </div>
      ) : null}

      {thread.draft_narrative !== null ? (
        <div className="space-y-2">
          <div className="text-xs uppercase tracking-wide text-mid-gray">
            {t("inbox.draftLabel")}
          </div>
          <div className="rounded-md bg-mid-gray/10 p-3 text-sm text-text whitespace-pre-wrap">
            {thread.draft_narrative.trim().length > 0
              ? thread.draft_narrative
              : t("inbox.draftEmpty")}
          </div>
        </div>
      ) : null}

      {thread.last_error ? (
        <div className="rounded-md border border-red-500/40 bg-red-500/10 p-3 text-sm text-red-200">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <span>{thread.last_error}</span>
            <Button
              onClick={handleRerun}
              size="sm"
              variant="secondary"
              disabled={isRetrying}
            >
              {t("inbox.rerunPrompt")}
            </Button>
          </div>
        </div>
      ) : null}

      {error ? (
        <div className="rounded-md border border-red-500/40 bg-red-500/10 p-3 text-sm text-red-200">
          {error}
        </div>
      ) : null}
    </div>
  );
};

export default InboxDetail;
