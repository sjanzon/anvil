// CodeMirror setup in the Forge look. Colors come from the CSS variables in
// app.css, so light and dark theme switch without reconfiguring the editor.
import { EditorState, Prec, type Extension } from "@codemirror/state";
import {
  EditorView,
  crosshairCursor,
  drawSelection,
  dropCursor,
  highlightActiveLine,
  highlightActiveLineGutter,
  highlightSpecialChars,
  keymap,
  lineNumbers,
  rectangularSelection,
} from "@codemirror/view";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import {
  HighlightStyle,
  bracketMatching,
  foldGutter,
  foldKeymap,
  indentOnInput,
  indentUnit,
  syntaxHighlighting,
} from "@codemirror/language";
import { highlightSelectionMatches, searchKeymap } from "@codemirror/search";
import { autocompletion, closeBrackets, closeBracketsKeymap, completionKeymap } from "@codemirror/autocomplete";
import { tags as t } from "@lezer/highlight";
import { languageFor } from "./languages";

const forgeTheme = EditorView.theme({
  "&": {
    height: "100%",
    color: "var(--code-text)",
    backgroundColor: "var(--rail)",
    fontSize: "0.8125rem",
  },
  // No ligatures: "->" must stay readable as two characters
  ".cm-scroller": { fontFamily: "var(--mono)", lineHeight: "1.6", fontVariantLigatures: "none" },
  ".cm-content": { caretColor: "var(--heat-3)", padding: "0.5rem 0" },
  "&.cm-focused": { outline: "none" },
  "&.cm-focused .cm-cursor": { borderLeftColor: "var(--heat-3)", borderLeftWidth: "2px" },
  "& .cm-selectionBackground": { backgroundColor: "var(--code-selection-blur)" },
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground": {
    backgroundColor: "var(--code-selection)",
  },
  ".cm-gutters": {
    backgroundColor: "var(--rail)",
    color: "var(--faint)",
    border: "none",
    borderRight: "1px solid var(--line)",
  },
  ".cm-lineNumbers .cm-gutterElement": { padding: "0 0.6rem 0 0.9rem" },
  ".cm-activeLine": { backgroundColor: "var(--hover-tint)" },
  ".cm-activeLineGutter": { backgroundColor: "transparent", color: "var(--heat-3)" },
  ".cm-foldGutter .cm-gutterElement": { color: "var(--faint)", padding: "0 0.25rem" },
  ".cm-foldPlaceholder": {
    backgroundColor: "var(--face-hi)",
    border: "1px solid var(--line)",
    color: "var(--muted)",
  },
  "&.cm-focused .cm-matchingBracket": {
    backgroundColor: "color-mix(in srgb, var(--heat-3) 20%, transparent)",
    outline: "1px solid color-mix(in srgb, var(--heat-3) 55%, transparent)",
  },
  "&.cm-focused .cm-nonmatchingBracket": { color: "var(--err)" },
  ".cm-selectionMatch": { backgroundColor: "color-mix(in srgb, var(--temper-blue) 18%, transparent)" },
  ".cm-searchMatch": {
    backgroundColor: "color-mix(in srgb, var(--heat-4) 22%, transparent)",
    outline: "1px solid color-mix(in srgb, var(--heat-4) 50%, transparent)",
  },
  ".cm-searchMatch.cm-searchMatch-selected": {
    backgroundColor: "color-mix(in srgb, var(--heat-3) 40%, transparent)",
  },
  ".cm-panels": {
    backgroundColor: "var(--face)",
    color: "var(--text)",
    fontFamily: "var(--ui)",
    fontSize: "var(--t-base)",
  },
  ".cm-panels.cm-panels-top": { borderBottom: "1px solid var(--line)" },
  ".cm-panels.cm-panels-bottom": { borderTop: "1px solid var(--line)" },
  ".cm-panel.cm-search": { padding: "0.45rem 2rem 0.45rem 0.6rem" },
  ".cm-panel.cm-search label": { fontSize: "var(--t-small)", color: "var(--muted)" },
  ".cm-textfield": {
    backgroundColor: "var(--rail)",
    color: "var(--text)",
    border: "1px solid var(--line)",
    borderRadius: "6px",
    padding: "0.2rem 0.45rem",
    fontFamily: "var(--mono)",
    fontSize: "var(--t-small)",
  },
  ".cm-textfield:focus": { outline: "none", borderColor: "var(--heat-3)" },
  ".cm-button": {
    backgroundImage: "none",
    backgroundColor: "var(--face-hi)",
    color: "var(--text)",
    border: "1px solid var(--line)",
    borderRadius: "6px",
    padding: "0.15rem 0.55rem",
    fontSize: "var(--t-small)",
  },
  ".cm-button:active": { backgroundImage: "none", backgroundColor: "var(--line)" },
  ".cm-panel button[name=close]": { color: "var(--muted)", fontSize: "1rem" },
  ".cm-tooltip": {
    backgroundColor: "var(--face)",
    color: "var(--text)",
    border: "1px solid var(--line-hi)",
    borderRadius: "8px",
    boxShadow: "0 8px 24px var(--shadow)",
    overflow: "hidden",
  },
  ".cm-tooltip-autocomplete > ul": { fontFamily: "var(--mono)", fontSize: "var(--t-small)" },
  ".cm-tooltip-autocomplete > ul > li[aria-selected]": {
    backgroundColor: "color-mix(in srgb, var(--heat-3) 22%, transparent)",
    color: "var(--text)",
  },
});

/** Token colors: the temper colors of the Forge palette */
const forgeHighlight = HighlightStyle.define([
  { tag: [t.keyword, t.modifier, t.controlKeyword, t.operatorKeyword, t.definitionKeyword], color: "var(--code-keyword)" },
  { tag: [t.string, t.special(t.string), t.regexp, t.character], color: "var(--code-string)" },
  { tag: [t.number, t.bool, t.null, t.atom], color: "var(--code-number)" },
  { tag: [t.comment, t.lineComment, t.blockComment, t.docComment], color: "var(--code-comment)", fontStyle: "italic" },
  { tag: [t.function(t.variableName), t.function(t.propertyName), t.macroName], color: "var(--code-function)" },
  { tag: [t.definition(t.function(t.variableName))], color: "var(--code-function)", fontWeight: "600" },
  { tag: [t.typeName, t.className, t.namespace, t.definition(t.typeName)], color: "var(--code-type)" },
  { tag: [t.tagName, t.angleBracket], color: "var(--code-tag)" },
  { tag: [t.attributeName], color: "var(--code-attribute)" },
  { tag: [t.attributeValue], color: "var(--code-string)" },
  { tag: [t.propertyName], color: "var(--code-property)" },
  { tag: [t.variableName], color: "var(--code-variable)" },
  // Declared names and INI keys; server variables like %{REQUEST_URI}
  { tag: [t.definition(t.variableName), t.special(t.variableName)], color: "var(--code-property)" },
  { tag: [t.quote], color: "var(--code-string)" },
  { tag: [t.processingInstruction, t.meta, t.annotation], color: "var(--code-meta)" },
  { tag: [t.self, t.standard(t.variableName)], color: "var(--code-keyword)", fontStyle: "italic" },
  { tag: [t.operator, t.punctuation, t.separator, t.bracket], color: "var(--code-punctuation)" },
  { tag: [t.heading], color: "var(--code-tag)", fontWeight: "700" },
  { tag: [t.strong], fontWeight: "700" },
  { tag: [t.emphasis], fontStyle: "italic" },
  { tag: [t.link, t.url], color: "var(--code-function)", textDecoration: "underline" },
  { tag: [t.invalid], color: "var(--err)" },
]);

/** Indentation the file already uses: tabs, or the smallest space indent */
function detectIndent(text: string): string {
  let tabs = 0;
  const widths = new Map<number, number>();
  for (const line of text.split("\n", 2000)) {
    if (line.startsWith("\t")) tabs++;
    else {
      const m = /^( +)\S/.exec(line);
      if (m) widths.set(m[1].length, (widths.get(m[1].length) ?? 0) + 1);
    }
  }
  const spaced = [...widths.values()].reduce((a, b) => a + b, 0);
  if (tabs > spaced) return "\t";
  for (const w of [2, 4, 3, 8]) if ((widths.get(w) ?? 0) > 0) return " ".repeat(w);
  return "    ";
}

export interface Hooks {
  /** Every change of text or cursor */
  onUpdate: (state: EditorState) => void;
  /** Ctrl+S */
  onSave: () => void;
}

/** A fresh editor state for a file */
export async function createState(fileName: string, text: string, hooks: Hooks): Promise<EditorState> {
  const language = languageFor(fileName);
  const unit = detectIndent(text);
  const extensions: Extension[] = [
    Prec.highest(
      keymap.of([
        {
          key: "Mod-s",
          run: () => {
            hooks.onSave();
            return true;
          },
          preventDefault: true,
        },
      ]),
    ),
    lineNumbers(),
    highlightActiveLineGutter(),
    highlightSpecialChars(),
    history(),
    foldGutter({ openText: "▾", closedText: "▸" }),
    drawSelection(),
    dropCursor(),
    EditorState.allowMultipleSelections.of(true),
    indentOnInput(),
    indentUnit.of(unit),
    EditorState.tabSize.of(unit === "\t" ? 4 : unit.length),
    syntaxHighlighting(forgeHighlight),
    bracketMatching(),
    closeBrackets(),
    autocompletion(),
    rectangularSelection(),
    crosshairCursor(),
    highlightActiveLine(),
    highlightSelectionMatches(),
    keymap.of([
      ...closeBracketsKeymap,
      ...defaultKeymap,
      ...searchKeymap,
      ...historyKeymap,
      ...foldKeymap,
      ...completionKeymap,
      indentWithTab,
    ]),
    forgeTheme,
    EditorView.updateListener.of((u) => {
      if (u.docChanged || u.selectionSet) hooks.onUpdate(u.state);
    }),
  ];
  if (language) {
    try {
      extensions.push(await language.load());
    } catch {
      // Without highlighting rather than not at all
    }
  }
  return EditorState.create({ doc: text, extensions });
}

export { languageFor };
