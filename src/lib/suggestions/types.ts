export interface SuggestionContext {
  text: string;
  cursorOffset: number;
  requestId: number;
}

export interface SuggestionResult {
  text: string;
  requestId: number;
}

export interface SuggestionProvider {
  getSuggestion: (context: SuggestionContext) => Promise<SuggestionResult>;
}
