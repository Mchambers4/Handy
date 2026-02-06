import { useEffect, useRef } from "react";
import {
  EditorState,
  StateEffect,
  StateField,
  type TransactionSpec,
} from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  EditorView,
  keymap,
  type ViewUpdate,
  WidgetType,
} from "@codemirror/view";
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import {
  createMockSuggestionProvider,
  type SuggestionContext,
} from "@/lib/suggestions/mockSuggestionProvider";
import { notesTheme } from "./notesTheme";

interface SuggestionProvider {
  getSuggestion: (context: SuggestionContext) => Promise<{ text: string }>;
}

interface NotesEditorProps {
  value: string;
  onChange: (value: string) => void;
  onBlur?: () => void;
  onFocus?: () => void;
  className?: string;
  suggestionDelayMs?: number;
  suggestionProvider?: SuggestionProvider;
}

class GhostTextWidget extends WidgetType {
  private text: string;

  constructor(text: string) {
    super();
    this.text = text;
  }

  toDOM() {
    const span = document.createElement("span");
    span.className = "cm-ghost-text";
    span.textContent = this.text;
    return span;
  }
}

const setSuggestionEffect = StateEffect.define<{ from: number; text: string }>();
const clearSuggestionEffect = StateEffect.define<null>();

const suggestionField = StateField.define<DecorationSet>({
  create() {
    return Decoration.none;
  },
  update(decorations, transaction) {
    let nextDecorations = decorations.map(transaction.changes);

    for (const effect of transaction.effects) {
      if (effect.is(setSuggestionEffect)) {
        const { from, text } = effect.value;
        if (!text) {
          return Decoration.none;
        }
        const widget = Decoration.widget({
          widget: new GhostTextWidget(text),
          side: 1,
        });
        return Decoration.set([widget.range(from)]);
      }
      if (effect.is(clearSuggestionEffect)) {
        return Decoration.none;
      }
    }

    return nextDecorations;
  },
  provide: (field) => EditorView.decorations.from(field),
});

const isSuggestionEligible = (text: string, cursorOffset: number) => {
  const nextChar = text[cursorOffset] ?? "";
  if (nextChar && !/\s/.test(nextChar) && nextChar !== "\n") {
    return false;
  }

  const prevChar = cursorOffset > 0 ? text[cursorOffset - 1] : "";
  return /[A-Za-z0-9']/.test(prevChar);
};

const NotesEditor = ({
  value,
  onChange,
  onBlur,
  onFocus,
  className,
  suggestionDelayMs = 100,
  suggestionProvider,
}: NotesEditorProps) => {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const viewRef = useRef<EditorView | null>(null);
  const onChangeRef = useRef(onChange);
  const onBlurRef = useRef(onBlur);
  const onFocusRef = useRef(onFocus);
  const suggestionTextRef = useRef("");
  const suggestionTimeoutRef = useRef<number | null>(null);
  const suggestionRequestIdRef = useRef(0);
  const providerRef = useRef(
    suggestionProvider ?? createMockSuggestionProvider(),
  );
  const initialValueRef = useRef(value);

  useEffect(() => {
    onChangeRef.current = onChange;
  }, [onChange]);

  useEffect(() => {
    onBlurRef.current = onBlur;
  }, [onBlur]);

  useEffect(() => {
    onFocusRef.current = onFocus;
  }, [onFocus]);

  useEffect(() => {
    if (suggestionProvider) {
      providerRef.current = suggestionProvider;
    }
  }, [suggestionProvider]);

  const clearSuggestion = (view: EditorView) => {
    if (!suggestionTextRef.current) {
      return;
    }
    suggestionTextRef.current = "";
    view.dispatch({ effects: clearSuggestionEffect.of(null) });
  };

  const applySuggestion = (view: EditorView) => {
    const suggestion = suggestionTextRef.current;
    if (!suggestion) {
      return false;
    }

    const cursor = view.state.selection.main;
    const newCursor = cursor.to + suggestion.length;
    const transaction: TransactionSpec = {
      changes: { from: cursor.to, insert: suggestion },
      selection: { anchor: newCursor },
      effects: clearSuggestionEffect.of(null),
    };
    suggestionTextRef.current = "";
    view.dispatch(transaction);
    return true;
  };

  const scheduleSuggestion = (view: EditorView) => {
    if (suggestionTimeoutRef.current) {
      window.clearTimeout(suggestionTimeoutRef.current);
    }

    const requestId = suggestionRequestIdRef.current + 1;
    suggestionRequestIdRef.current = requestId;

    suggestionTimeoutRef.current = window.setTimeout(async () => {
      const selection = view.state.selection.main;
      if (!selection.empty || view.composing) {
        clearSuggestion(view);
        return;
      }

      const text = view.state.doc.toString();
      const cursorOffset = selection.to;
      if (!isSuggestionEligible(text, cursorOffset)) {
        clearSuggestion(view);
        return;
      }

      const suggestionResult = await providerRef.current.getSuggestion({
        text,
        cursorOffset,
        requestId,
      });

      if (requestId !== suggestionRequestIdRef.current) {
        return;
      }

      const suggestionText = suggestionResult.text;
      if (!suggestionText) {
        clearSuggestion(view);
        return;
      }

      suggestionTextRef.current = suggestionText;
      view.dispatch({
        effects: setSuggestionEffect.of({
          from: cursorOffset,
          text: suggestionText,
        }),
      });
    }, suggestionDelayMs);
  };

  useEffect(() => {
    if (!containerRef.current || viewRef.current) {
      return;
    }

    const updateListener = EditorView.updateListener.of(
      (update: ViewUpdate) => {
        if (update.docChanged) {
          onChangeRef.current(update.state.doc.toString());
        }

        if (update.docChanged || update.selectionSet) {
          clearSuggestion(update.view);
          scheduleSuggestion(update.view);
        }
      },
    );

    const view = new EditorView({
      state: EditorState.create({
        doc: initialValueRef.current,
        selection: { anchor: initialValueRef.current.length },
        extensions: [
          EditorView.lineWrapping,
          history(),
          keymap.of([
            {
              key: "Tab",
              run: (editorView) => applySuggestion(editorView),
            },
            {
              key: "Escape",
              run: (editorView) => {
                clearSuggestion(editorView);
                return true;
              },
            },
            ...defaultKeymap,
            ...historyKeymap,
          ]),
          updateListener,
          EditorView.domEventHandlers({
            blur: () => onBlurRef.current?.(),
            focus: () => onFocusRef.current?.(),
          }),
          suggestionField,
          notesTheme,
        ],
      }),
      parent: containerRef.current,
    });

    viewRef.current = view;
    scheduleSuggestion(view);

    return () => {
      if (suggestionTimeoutRef.current) {
        window.clearTimeout(suggestionTimeoutRef.current);
      }
      view.destroy();
      viewRef.current = null;
    };
  }, [suggestionDelayMs]);

  useEffect(() => {
    const view = viewRef.current;
    if (!view) {
      return;
    }

    const currentValue = view.state.doc.toString();
    if (value === currentValue) {
      return;
    }

    view.dispatch({
      changes: {
        from: 0,
        to: currentValue.length,
        insert: value,
      },
      selection: { anchor: value.length },
    });
  }, [value]);

  return <div ref={containerRef} className={className} />;
};

export default NotesEditor;
