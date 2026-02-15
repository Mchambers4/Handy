import { useEffect, useRef, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { commands, type HistoryEntry } from "@/bindings";
import {
  createFuseSuggestionProvider,
  type FuseSuggestionProvider,
  type TranscriptSuggestionEntry,
} from "@/lib/suggestions/fuseSuggestionProvider";

const buildTranscriptEntries = (
  entries: HistoryEntry[],
): TranscriptSuggestionEntry[] =>
  entries
    .filter((entry) => entry.archived_at === null)
    .map((entry) => ({
      id: entry.id,
      timestamp: entry.timestamp,
      text: entry.post_processed_text ?? "",
    }))
    .filter((entry) => entry.text.trim().length > 0);

export const useTranscriptTypeaheadProvider = (): {
  provider: FuseSuggestionProvider;
  transcriptCount: number;
  transcriptEntries: TranscriptSuggestionEntry[];
} => {
  const providerRef = useRef<FuseSuggestionProvider>(
    createFuseSuggestionProvider(),
  );
  const [transcriptCount, setTranscriptCount] = useState(0);
  const [transcriptEntries, setTranscriptEntries] = useState<
    TranscriptSuggestionEntry[]
  >([]);

  useEffect(() => {
    let unlistenHistory: UnlistenFn | null = null;

    const refreshTranscripts = async () => {
      const result = await commands.getHistoryEntries();
      if (result.status === "ok") {
        const transcriptEntries = buildTranscriptEntries(result.data);
        providerRef.current.setTranscripts(transcriptEntries);
        setTranscriptCount(transcriptEntries.length);
        setTranscriptEntries(transcriptEntries);
      } else {
        console.error(
          "Failed to load transcripts for typeahead:",
          result.error,
        );
      }
    };

    void refreshTranscripts();

    listen("history-updated", () => {
      void refreshTranscripts();
    }).then((unlisten) => {
      unlistenHistory = unlisten;
    });

    return () => {
      if (unlistenHistory) {
        unlistenHistory();
      }
    };
  }, []);

  return { provider: providerRef.current, transcriptCount, transcriptEntries };
};
