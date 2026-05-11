import React from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../../ui/Button";
import type { ReportVersionSummary } from "@/bindings";

interface HistoryEntryReportPanelProps {
  entryId: number;
  isSelectedFinal: boolean;
  shouldShowVersionSelector: boolean;
  selectedVersionId: string | null;
  isLoadingVersions: boolean;
  reportVersions: ReportVersionSummary[];
  latestFinalVersionId: string | null;
  currentDraftId: string | null;
  reportVersionError: string | null;
  draftReportContent: string;
  isOlderDraftSelected: boolean;
  isCurrentDraftSelected: boolean;
  shouldShowInitialRewriteDraft: boolean;
  isRegeneratingNarrative: boolean;
  isSaveDraftEnabled: boolean;
  isSavingDraft: boolean;
  isFinalizingReport: boolean;
  canRegenerateNarrative: boolean;
  isMakingEditableCopy: boolean;
  hasSelectedVersion: boolean;
  isSubmittingPassOn: boolean;
  passOnUiState: "idle" | "sending" | "sent";
  passOnStatus: string | null;
  sendTargetFinalVersionId: string | null;
  onSelectVersion: (event: React.ChangeEvent<HTMLSelectElement>) => void;
  onDraftReportContentChange: (value: string) => void;
  onRegenerateNarrative: () => void;
  onFinalizeReport: () => void;
  onSaveDraft: () => void;
  onContinueFromThisDraft: () => void;
  onMakeEditableCopy: () => void;
  onSendPassOn: () => void;
}

export const HistoryEntryReportPanel: React.FC<
  HistoryEntryReportPanelProps
> = ({
  entryId,
  isSelectedFinal,
  shouldShowVersionSelector,
  selectedVersionId,
  isLoadingVersions,
  reportVersions,
  latestFinalVersionId,
  currentDraftId,
  reportVersionError,
  draftReportContent,
  isOlderDraftSelected,
  isCurrentDraftSelected,
  shouldShowInitialRewriteDraft,
  isRegeneratingNarrative,
  isSaveDraftEnabled,
  isSavingDraft,
  isFinalizingReport,
  canRegenerateNarrative,
  isMakingEditableCopy,
  hasSelectedVersion,
  isSubmittingPassOn,
  passOnUiState,
  passOnStatus,
  sendTargetFinalVersionId,
  onSelectVersion,
  onDraftReportContentChange,
  onRegenerateNarrative,
  onFinalizeReport,
  onSaveDraft,
  onContinueFromThisDraft,
  onMakeEditableCopy,
  onSendPassOn,
}) => {
  const { t } = useTranslation();

  return (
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
              htmlFor={`report-version-${entryId}`}
              className="text-[10px] font-semibold tracking-[0.2em] text-mid-gray"
            >
              {t("settings.history.viewVersions")}
            </label>
            <select
              id={`report-version-${entryId}`}
              className="rounded border border-mid-gray/30 bg-background px-2 py-1 text-xs text-text/85"
              value={selectedVersionId ?? ""}
              onChange={onSelectVersion}
              disabled={isLoadingVersions || reportVersions.length === 0}
            >
              {reportVersions.length === 0 ? (
                <option value="">
                  {t("settings.history.draftReportLabel")}
                </option>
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
                        : version.id === currentDraftId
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
        onChange={(event) => onDraftReportContentChange(event.target.value)}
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
            onClick={onRegenerateNarrative}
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
              onClick={onFinalizeReport}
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
                onClick={onRegenerateNarrative}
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
              onClick={onSaveDraft}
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
              onClick={onContinueFromThisDraft}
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
            onClick={onMakeEditableCopy}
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
            onClick={onRegenerateNarrative}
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
            data-testid={`send-pass-on-${entryId}`}
            onClick={onSendPassOn}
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
            data-testid={`pass-on-status-${entryId}`}
            className="text-xs text-text/60 uppercase tracking-[0.12em]"
          >
            {t("settings.history.passOnSent", "Pass-On Sent")}
          </span>
        ) : null}
      </div>
    </section>
  );
};
