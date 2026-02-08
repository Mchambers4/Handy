import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useQaInbox } from "@/hooks/useQaInbox";
import InboxDetail from "@/components/inbox/InboxDetail";

const formatStatus = (status: string) => status.split("_").join(" ");

const InboxView: React.FC = () => {
  const { t } = useTranslation();
  const { threads, isLoading, error } = useQaInbox();
  const [activeThreadId, setActiveThreadId] = useState<string | null>(null);

  useEffect(() => {
    if (!activeThreadId && threads.length > 0) {
      setActiveThreadId(threads[0].thread_id);
    }
  }, [activeThreadId, threads]);

  if (isLoading) {
    return (
      <div className="max-w-3xl w-full mx-auto space-y-6">
        <div className="space-y-2">
          <div className="px-4">
            <h2 className="text-xs font-medium text-mid-gray uppercase tracking-wide">
              {t("inbox.title")}
            </h2>
          </div>
          <div className="bg-background border border-mid-gray/20 rounded-lg overflow-visible">
            <div className="px-4 py-3 text-center text-text/60">
              {t("inbox.loading")}
            </div>
          </div>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="max-w-3xl w-full mx-auto space-y-6">
        <div className="space-y-2">
          <div className="px-4">
            <h2 className="text-xs font-medium text-mid-gray uppercase tracking-wide">
              {t("inbox.title")}
            </h2>
          </div>
          <div className="bg-background border border-mid-gray/20 rounded-lg overflow-visible">
            <div className="px-4 py-3 text-center text-text/60">
              {error}
            </div>
          </div>
        </div>
      </div>
    );
  }

  if (threads.length === 0) {
    return (
      <div className="max-w-3xl w-full mx-auto space-y-6">
        <div className="space-y-2">
          <div className="px-4">
            <h2 className="text-xs font-medium text-mid-gray uppercase tracking-wide">
              {t("inbox.title")}
            </h2>
          </div>
          <div className="bg-background border border-mid-gray/20 rounded-lg overflow-visible">
            <div className="px-4 py-3 text-center text-text/60">
              {t("inbox.empty")}
            </div>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="max-w-5xl w-full mx-auto space-y-6">
      <div className="space-y-2">
        <div className="px-4">
          <h2 className="text-xs font-medium text-mid-gray uppercase tracking-wide">
            {t("inbox.title")}
          </h2>
        </div>
        <div className="flex gap-4">
          <div className="w-72 bg-background border border-mid-gray/20 rounded-lg overflow-hidden">
            <div className="divide-y divide-mid-gray/20">
              {threads.map((thread) => (
                <button
                  key={thread.thread_id}
                  type="button"
                  onClick={() => setActiveThreadId(thread.thread_id)}
                  className={`w-full text-left px-4 py-3 transition-colors ${
                    activeThreadId === thread.thread_id
                      ? "bg-logo-primary/20"
                      : "hover:bg-mid-gray/10"
                  }`}
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="space-y-1">
                      <div className="text-sm font-medium text-text">
                        {thread.title}
                      </div>
                      {thread.current_question ? (
                        <div className="text-xs text-text/70 line-clamp-2">
                          {thread.current_question}
                        </div>
                      ) : null}
                    </div>
                    <div className="text-[10px] uppercase tracking-wide text-mid-gray">
                      {formatStatus(thread.status)}
                    </div>
                  </div>
                </button>
              ))}
            </div>
          </div>
          {activeThreadId ? (
            <InboxDetail threadId={activeThreadId} />
          ) : (
            <div className="flex-1 rounded-lg border border-mid-gray/20 p-4">
              <div className="text-sm text-text/60">
                {t("inbox.selectPrompt")}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export default InboxView;
