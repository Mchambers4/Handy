import Fuse from "fuse.js";
import type {
  SuggestionContext,
  SuggestionProvider,
  SuggestionResult,
} from "./types";

export interface TranscriptSuggestionEntry {
  id: number;
  text: string;
  timestamp: number;
}

export interface FuseSuggestionProvider {
  getSuggestion: SuggestionProvider["getSuggestion"];
  setTranscripts: (entries: TranscriptSuggestionEntry[]) => void;
}

const getWordPrefix = (text: string, cursorOffset: number) => {
  const slice = text.slice(0, cursorOffset);
  const match = slice.match(/([A-Za-z0-9']+)$/);
  return match ? match[1] : "";
};

const MAX_COMPLETION_WORDS = 24;
const MAX_COMPLETION_CHARS = 800;

const pickCompletion = (prefix: string, transcript: string) => {
  if (!prefix) {
    return "";
  }

  const prefixLower = prefix.toLowerCase();
  const transcriptLower = transcript.toLowerCase();
  const matchIndex = transcriptLower.indexOf(prefixLower);
  if (matchIndex === -1) {
    return "";
  }

  const startIndex = matchIndex + prefix.length;
  const remainder = transcript.slice(startIndex);
  if (!remainder) {
    return "";
  }

  let wordCount = 0;
  let lastWordEnd = 0;
  let inWord = false;

  for (let i = 0; i < remainder.length; i += 1) {
    const char = remainder[i];
    const isWordChar = /[A-Za-z0-9']/.test(char);

    if (isWordChar && !inWord) {
      inWord = true;
      wordCount += 1;
    } else if (!isWordChar && inWord) {
      inWord = false;
      lastWordEnd = i;
      if (wordCount >= MAX_COMPLETION_WORDS) {
        break;
      }
    }

    if (i + 1 >= MAX_COMPLETION_CHARS) {
      break;
    }
  }

  if (inWord) {
    lastWordEnd = remainder.length;
  }

  if (lastWordEnd <= 0) {
    return "";
  }

  return remainder.slice(0, lastWordEnd).trimEnd();
};

export const createFuseSuggestionProvider = (): FuseSuggestionProvider => {
  let entries: TranscriptSuggestionEntry[] = [];
  let fuse = new Fuse(entries, {
    keys: ["text"],
    includeScore: true,
    threshold: 0.35,
    ignoreLocation: true,
    minMatchCharLength: 2,
  });

  const setTranscripts = (nextEntries: TranscriptSuggestionEntry[]) => {
    entries = nextEntries;
    fuse = new Fuse(entries, {
      keys: ["text"],
      includeScore: true,
      threshold: 0.35,
      ignoreLocation: true,
      minMatchCharLength: 2,
    });
  };

  const getSuggestion = async (
    context: SuggestionContext,
  ): Promise<SuggestionResult> => {
    const prefix = getWordPrefix(context.text, context.cursorOffset);
    if (prefix.length < 2 || entries.length === 0) {
      return { text: "", requestId: context.requestId };
    }

    const results = fuse.search(prefix, { limit: 5 });
    for (const result of results) {
      const completion = pickCompletion(prefix, result.item.text);
      if (completion) {
        return { text: completion, requestId: context.requestId };
      }
    }

    return { text: "", requestId: context.requestId };
  };

  return { getSuggestion, setTranscripts };
};
