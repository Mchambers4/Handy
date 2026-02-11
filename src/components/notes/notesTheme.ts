import { EditorView } from "@codemirror/view";

export const notesTheme = EditorView.theme(
  {
    "&": {
      backgroundColor: "var(--color-background)",
      color: "var(--color-text)",
      fontFamily:
        "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, Liberation Mono, Courier New, monospace",
      fontSize: "16px",
      height: "100%",
    },
    ".cm-content": {
      caretColor: "var(--color-text)",
      padding: "24px",
    },
    ".cm-scroller": {
      fontFamily: "inherit",
    },
    ".cm-cursor, .cm-dropCursor": {
      borderLeftColor: "var(--color-text)",
    },
    "&.cm-focused .cm-selectionBackground, ::selection": {
      backgroundColor: "rgba(128, 128, 128, 0.25)",
    },
    ".cm-line": {
      padding: "0 2px",
    },
    ".cm-ghost-text": {
      color: "rgba(128, 128, 128, 0.6)",
    },
  },
  { dark: false },
);
