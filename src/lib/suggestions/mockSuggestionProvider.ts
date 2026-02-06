export interface SuggestionContext {
  text: string;
  cursorOffset: number;
  requestId: number;
}

export interface SuggestionResult {
  text: string;
  requestId: number;
}

const DICTIONARY: Record<string, string> = {
  th: "at",
  rem: "ember",
  mee: "ting",
  fol: "low up",
  act: "ion items",
  nex: "t steps",
  dat: "e",
  tod: "ay",
  not: "es",
};

const getWordPrefix = (text: string, cursorOffset: number) => {
  const slice = text.slice(0, cursorOffset);
  const match = slice.match(/([A-Za-z0-9']+)$/);
  return match ? match[1].toLowerCase() : "";
};

const computeSuggestion = (text: string, cursorOffset: number) => {
  const prefix = getWordPrefix(text, cursorOffset);
  if (prefix.length < 2) {
    return "";
  }

  const entry = Object.entries(DICTIONARY).find(([key]) =>
    prefix.startsWith(key),
  );

  return entry ? entry[1] : "";
};

export const createMockSuggestionProvider = () => ({
  getSuggestion: async (context: SuggestionContext): Promise<SuggestionResult> => {
    const suggestion = computeSuggestion(context.text, context.cursorOffset);
    return {
      text: suggestion,
      requestId: context.requestId,
    };
  },
});
