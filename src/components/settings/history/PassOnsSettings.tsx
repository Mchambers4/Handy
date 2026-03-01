import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useTranslation } from "react-i18next";
import { formatDateTime } from "@/utils/dateFormat";
import {
  mockGenerateBriefing,
  type PassOnBriefing,
} from "@/lib/briefing/mockGenerateBriefing";

type PassOnEntry = {
  id: number;
  title: string;
  timestamp: number;
  updated_at: number;
  pass_on_at: number;
  officer_name: string;
  narrative: string;
  final_version_id: string | null;
};

type PassOnPage = {
  items: PassOnEntry[];
  offset: number;
  limit: number;
  has_previous: boolean;
  has_next: boolean;
};

const PAGE_SIZE = 50;
const BRIEFING_DAYS = 7;

const formatBriefBuiltAt = (builtAt: number, locale: string) => {
  const date = new Date(builtAt);
  if (Number.isNaN(date.getTime())) {
    return "";
  }

  try {
    const datePart = new Intl.DateTimeFormat(locale, {
      month: "short",
      day: "numeric",
    }).format(date);
    const timePart = new Intl.DateTimeFormat(locale, {
      hour: "2-digit",
      minute: "2-digit",
      hour12: false,
    }).format(date);
    return `${datePart} at ${timePart}`;
  } catch {
    return date.toLocaleString();
  }
};

export const PassOnsSettings: React.FC = () => {
  const { t, i18n } = useTranslation();
  const [page, setPage] = useState<PassOnPage>({
    items: [],
    offset: 0,
    limit: PAGE_SIZE,
    has_previous: false,
    has_next: false,
  });
  const [loading, setLoading] = useState(true);
  const [selectedPassOnId, setSelectedPassOnId] = useState<number | null>(null);
  const [isCopying, setIsCopying] = useState(false);
  const [isOverflowOpen, setIsOverflowOpen] = useState(false);
  const [isRetracting, setIsRetracting] = useState(false);
  const [isGeneratingBriefing, setIsGeneratingBriefing] = useState(false);
  const [briefingError, setBriefingError] = useState<string | null>(null);
  const [briefing, setBriefing] = useState<PassOnBriefing | null>(null);
  const [isCopyingBriefing, setIsCopyingBriefing] = useState(false);
  const overflowRef = useRef<HTMLDivElement | null>(null);

  const loadPassOns = useCallback(async (offset: number, search: string) => {
    setLoading(true);
    try {
      const result = await invoke<PassOnPage>("list_pass_on_history_entries", {
        query: {
          limit: PAGE_SIZE,
          offset,
          query: null,
          date_from: null,
          date_to: null,
        },
      });

      setPage(result);
    } catch (error) {
      console.error("Failed to load pass-ons:", error);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadPassOns(0, "");
  }, [loadPassOns]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    void (async () => {
      unlisten = await listen("history-updated", () => {
        void loadPassOns(page.offset, "");
      });
    })();

    return () => {
      if (unlisten) {
        unlisten();
      }
    };
  }, [loadPassOns, page.offset]);

  useEffect(() => {
    if (page.items.length === 0) {
      setSelectedPassOnId(null);
      return;
    }

    const exists =
      selectedPassOnId !== null &&
      page.items.some((entry) => entry.id === selectedPassOnId);
    if (!exists) {
      setSelectedPassOnId(page.items[0].id);
    }
  }, [page.items, selectedPassOnId]);

  useEffect(() => {
    if (!isOverflowOpen) {
      return;
    }

    const handleOutsideClick = (event: MouseEvent) => {
      if (!overflowRef.current) {
        return;
      }

      if (!overflowRef.current.contains(event.target as Node)) {
        setIsOverflowOpen(false);
      }
    };

    document.addEventListener("mousedown", handleOutsideClick);
    return () => {
      document.removeEventListener("mousedown", handleOutsideClick);
    };
  }, [isOverflowOpen]);

  const selectedEntry = useMemo(
    () => page.items.find((entry) => entry.id === selectedPassOnId) ?? null,
    [page.items, selectedPassOnId],
  );

  const feedEntries = useMemo(() => {
    if (!selectedEntry) {
      return page.items;
    }

    return page.items.filter((entry) => entry.id !== selectedEntry.id);
  }, [page.items, selectedEntry]);

  const handleCopyForRms = useCallback(async () => {
    if (!selectedEntry || isCopying) {
      return;
    }

    try {
      setIsCopying(true);
      await navigator.clipboard.writeText(selectedEntry.narrative.trim());
      window.setTimeout(() => setIsCopying(false), 1200);
    } catch (error) {
      console.error("Failed to copy pass-on narrative:", error);
      setIsCopying(false);
    }
  }, [isCopying, selectedEntry]);

  const handleRetract = useCallback(async () => {
    if (!selectedEntry || isRetracting) {
      return;
    }

    try {
      setIsRetracting(true);
      setIsOverflowOpen(false);
      await invoke("retract_pass_on_history_entry", { id: selectedEntry.id });
      await loadPassOns(page.offset, "");
    } catch (error) {
      console.error("Failed to retract pass-on:", error);
    } finally {
      setIsRetracting(false);
    }
  }, [isRetracting, loadPassOns, page.offset, selectedEntry]);

  const onPrev = useCallback(() => {
    const nextOffset = Math.max(0, page.offset - PAGE_SIZE);
    void loadPassOns(nextOffset, "");
  }, [loadPassOns, page.offset]);

  const onNext = useCallback(() => {
    if (!page.has_next) {
      return;
    }

    void loadPassOns(page.offset + PAGE_SIZE, "");
  }, [loadPassOns, page.has_next, page.offset]);

  const passOnsInWindow = useMemo(() => {
    const nowSeconds = Math.floor(Date.now() / 1000);
    const cutoff = nowSeconds - BRIEFING_DAYS * 24 * 60 * 60;

    const inWindow = page.items.filter((entry) => entry.pass_on_at >= cutoff);
    return inWindow.length > 0 ? inWindow : page.items;
  }, [page.items]);

  const handleGenerateBriefing = useCallback(async () => {
    if (isGeneratingBriefing) {
      return;
    }

    setIsGeneratingBriefing(true);
    setBriefingError(null);

    try {
      const officerName = selectedEntry?.officer_name?.trim() || undefined;
      const generatedBriefing = await mockGenerateBriefing({
        officerName,
        days: BRIEFING_DAYS,
        passOns: passOnsInWindow.map((entry) => ({
          id: entry.id,
          pass_on_at: entry.pass_on_at,
          officer_name: entry.officer_name,
          narrative: entry.narrative,
        })),
      });

      setBriefing(generatedBriefing);
    } catch (error) {
      console.error("Failed to generate operational briefing:", error);
      setBriefingError(
        t(
          "settings.passOns.briefing.buildError",
          "Unable to build shift brief right now. Please try again.",
        ),
      );
    } finally {
      setIsGeneratingBriefing(false);
    }
  }, [isGeneratingBriefing, passOnsInWindow, selectedEntry?.officer_name, t]);

  const briefingPlainText = useMemo(() => {
    if (!briefing) {
      return "";
    }

    const bulletLines = briefing.bullets.map((bullet) => `- ${bullet}`).join("\n");
    const watchLines = briefing.watchForTonight
      .map((item) => `- ${item}`)
      .join("\n");
    const builtAtLabel = formatBriefBuiltAt(briefing.builtAt, i18n.language);

    return `${t("settings.passOns.briefing.cardLabel", "SHIFT BRIEF")}\n${briefing.headline}${
      bulletLines ? `\n\n${bulletLines}` : ""
    }${watchLines ? `\n\n${t("settings.passOns.briefing.watchForTonight", "Watch For Tonight")}\n${watchLines}` : ""}\n\n${t(
      "settings.passOns.briefing.footerPrimary",
      "Built from agency pass-ons from the last {{days}} days.",
      { days: BRIEFING_DAYS },
    )}\n${t(
      "settings.passOns.briefing.footerSecondary",
      "Includes notes across all shifts.",
    )}\n${t("settings.passOns.briefing.builtAt", "Brief built {{time}}", {
      time: builtAtLabel,
    })}`;
  }, [briefing, i18n.language, t]);

  const handleCopyBriefing = useCallback(async () => {
    if (!briefing || isCopyingBriefing) {
      return;
    }

    try {
      setIsCopyingBriefing(true);
      await navigator.clipboard.writeText(briefingPlainText);
      window.setTimeout(() => setIsCopyingBriefing(false), 1200);
    } catch (error) {
      console.error("Failed to copy briefing:", error);
      setIsCopyingBriefing(false);
    }
  }, [briefing, briefingPlainText, isCopyingBriefing]);

  return (
    <div className="w-full h-full flex flex-col gap-3 p-4 overflow-hidden">
      <div className="flex items-center gap-3">
        <h2 className="text-lg font-semibold text-text">
          {t("settings.passOns.title", "Pass Ons")}
        </h2>
      </div>

      <section className="recordings-hero rounded-lg border border-mid-gray/30 p-6 shadow-md space-y-4">
        <div className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
          <div className="space-y-1">
            <h3 className="text-base font-semibold text-text">
              {t("settings.passOns.briefing.title", "Shift Brief")}
            </h3>
            <p className="text-sm text-text/75">
              {t(
                "settings.passOns.briefing.helper",
                "Pulls together recent pass-ons across the agency into a quick operational read.",
              )}
            </p>
            <p className="text-xs text-text/60">
              {t(
                "settings.passOns.briefing.hint",
                "For situational awareness before shift, not an official report.",
              )}
            </p>
          </div>
          <div className="flex items-center gap-2 self-start">
            {briefing ? (
              <button
                type="button"
                onClick={() => void handleGenerateBriefing()}
                disabled={isGeneratingBriefing}
                className="rounded-md border border-mid-gray/20 px-3 py-1.5 text-xs font-medium text-text hover:bg-mid-gray/10 disabled:opacity-60"
              >
                {t("settings.passOns.briefing.refresh", "Refresh Brief")}
              </button>
            ) : null}
            {briefing ? (
              <button
                type="button"
                onClick={() => void handleCopyBriefing()}
                disabled={isGeneratingBriefing || isCopyingBriefing}
                className="rounded-md border border-mid-gray/20 px-3 py-1.5 text-xs font-medium text-text hover:bg-mid-gray/10 disabled:opacity-60"
              >
                {isCopyingBriefing
                  ? t("settings.passOns.briefing.copied", "Copied")
                  : t("settings.passOns.briefing.copy", "Copy Brief")}
              </button>
            ) : null}
            {!briefing ? (
              <button
                type="button"
                onClick={() => void handleGenerateBriefing()}
                disabled={isGeneratingBriefing}
                className="rounded-md border border-logo-primary/40 bg-logo-primary/15 px-3 py-1.5 text-xs font-semibold text-text hover:bg-logo-primary/20 disabled:opacity-60"
              >
                {isGeneratingBriefing
                  ? t("settings.passOns.briefing.building", "Building Brief...")
                  : briefingError
                    ? t("settings.passOns.briefing.tryAgain", "Try Again")
                    : t("settings.passOns.briefing.build", "Build Shift Brief")}
              </button>
            ) : null}
          </div>
        </div>

        {briefingError ? (
          <p className="text-xs text-red-300">{briefingError}</p>
        ) : null}

        {briefing ? (
          <div className="rounded-md border border-mid-gray/20 bg-mid-gray/3 p-4 space-y-3">
            <div>
              <div className="text-[11px] font-semibold tracking-[0.2em] uppercase text-mid-gray">
                {t("settings.passOns.briefing.cardLabel", "SHIFT BRIEF")}
              </div>
              <p className="text-sm font-medium text-text mt-1">{briefing.headline}</p>
            </div>
            <ul className="space-y-1.5 list-disc pl-4 text-sm text-text/85">
              {briefing.bullets.map((bullet, index) => (
                <li key={`${bullet}-${index}`}>{bullet}</li>
              ))}
            </ul>
            {briefing.watchForTonight.length > 0 ? (
              <div className="space-y-1.5">
                <div className="text-[11px] font-semibold tracking-[0.16em] uppercase text-mid-gray">
                  {t("settings.passOns.briefing.watchForTonight", "Watch For Tonight")}
                </div>
                <ul className="space-y-1.5 list-disc pl-4 text-sm text-text/85">
                  {briefing.watchForTonight.map((item, index) => (
                    <li key={`${item}-${index}`}>{item}</li>
                  ))}
                </ul>
              </div>
            ) : null}
            <div className="text-xs text-text/60">
              {t(
                "settings.passOns.briefing.footerPrimary",
                "Built from agency pass-ons from the last {{days}} days.",
                { days: BRIEFING_DAYS },
              )}
            </div>
            <div className="text-xs text-text/60">
              {t(
                "settings.passOns.briefing.footerSecondary",
                "Includes notes across all shifts.",
              )}
            </div>
            <div className="text-[11px] text-text/55">
              {t("settings.passOns.briefing.builtAt", "Brief built {{time}}", {
                time: formatBriefBuiltAt(briefing.builtAt, i18n.language),
              })}
            </div>
          </div>
        ) : null}
      </section>

      {loading && page.items.length === 0 ? (
        <div className="flex-1 flex items-center justify-center text-text/70">
          {t("settings.passOns.loading", "Loading pass-ons...")}
        </div>
      ) : page.items.length === 0 ? (
        <div className="flex-1 flex flex-col items-center justify-center gap-3 text-text/70">
          <p>{t("settings.passOns.empty", "No pass-ons yet.")}</p>
          <p className="text-xs text-text/60">
            {t("settings.passOns.emptyHint", "Send a finalized report as a pass-on to see it here.")}
          </p>
        </div>
      ) : selectedEntry ? (
        <>
          <div className="rounded-lg border border-mid-gray/20 bg-background p-4 space-y-3">
            <div className="flex items-start justify-between gap-3">
              <div>
                <div className="text-sm font-semibold text-text">
                  {selectedEntry.officer_name.trim().length > 0
                    ? selectedEntry.officer_name
                    : t("settings.passOns.officerFallback", "Officer")}
                </div>
                <div className="text-xs text-text/65">
                  {formatDateTime(String(selectedEntry.pass_on_at), i18n.language)}
                </div>
              </div>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => void handleCopyForRms()}
                  disabled={isCopying || isRetracting}
                  className="rounded-md border border-mid-gray/20 px-3 py-1.5 text-xs font-medium text-text hover:bg-mid-gray/10 disabled:opacity-60"
                >
                  {isCopying
                    ? t("settings.passOns.copied", "Copied")
                    : t("settings.history.copyForRms", "Copy for RMS")}
                </button>
                <div ref={overflowRef} className="relative">
                  <button
                    type="button"
                    onClick={() => setIsOverflowOpen((open) => !open)}
                    disabled={isRetracting}
                    className="h-8 w-8 rounded-md border border-mid-gray/20 text-text hover:bg-mid-gray/10 disabled:opacity-60"
                    aria-label={t("settings.passOns.more", "More")}
                  >
                    <span aria-hidden>⋯</span>
                  </button>
                  {isOverflowOpen ? (
                    <div className="absolute right-0 top-9 z-10 min-w-[10rem] rounded-md border border-mid-gray/20 bg-background p-1 shadow-lg">
                      <button
                        type="button"
                        onClick={() => void handleRetract()}
                        disabled={isRetracting}
                        className="w-full rounded px-2 py-1.5 text-left text-xs font-medium text-text hover:bg-mid-gray/10 disabled:opacity-60"
                      >
                        {t("settings.passOns.retract", "Retract")}
                      </button>
                    </div>
                  ) : null}
                </div>
              </div>
            </div>
            <p className="text-sm text-text/90 whitespace-pre-wrap">
              {selectedEntry.narrative.trim().length > 0
                ? selectedEntry.narrative
                : t("settings.passOns.noNarrative", "No pass-on narrative available.")}
            </p>
          </div>

          {feedEntries.length > 0 ? (
            <div className="flex-1 overflow-auto rounded-md border border-mid-gray/20 p-3 space-y-3">
              {feedEntries.map((entry) => (
                <button
                  key={entry.id}
                  type="button"
                  onClick={() => setSelectedPassOnId(entry.id)}
                  className="w-full rounded-md border border-mid-gray/20 bg-background px-4 py-3 text-left hover:bg-mid-gray/5"
                >
                  <div className="text-sm font-semibold text-text">
                    {entry.officer_name.trim().length > 0
                      ? entry.officer_name
                      : t("settings.passOns.officerFallback", "Officer")}
                  </div>
                  <div className="text-xs text-text/65 mb-2">
                    {formatDateTime(String(entry.pass_on_at), i18n.language)}
                  </div>
                  <p className="text-sm text-text/90 whitespace-pre-wrap">
                    {entry.narrative.trim().length > 0
                      ? entry.narrative
                      : t("settings.passOns.noNarrative", "No pass-on narrative available.")}
                  </p>
                </button>
              ))}
            </div>
          ) : null}
        </>
      ) : null}

      <div className="flex items-center justify-end gap-2">
        <button
          type="button"
          onClick={onPrev}
          disabled={!page.has_previous || loading}
          className="rounded-md border border-mid-gray/20 px-3 py-1.5 text-xs font-medium text-text disabled:opacity-50"
        >
          {t("settings.archive.previous", "Previous")}
        </button>
        <button
          type="button"
          onClick={onNext}
          disabled={!page.has_next || loading}
          className="rounded-md border border-mid-gray/20 px-3 py-1.5 text-xs font-medium text-text disabled:opacity-50"
        >
          {t("settings.archive.next", "Next")}
        </button>
      </div>
    </div>
  );
};
