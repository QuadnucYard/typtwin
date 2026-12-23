import { closeBrackets, closeBracketsKeymap } from "@codemirror/autocomplete";
import { bracketMatching, syntaxTree } from "@codemirror/language";
import { EditorState } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";

import type { Language } from "../converter/client";
import { textmate } from "./textmate";

// A closing dollar can follow a newly opened group, as in $abs(|)$.
// Leave apostrophes alone in prose.
const brackets = ["(", "[", "{", "$"];
const before = ")]}:;>,$.\\";
const typstPairs = [...brackets, '"', "`"];
const modes = {
  typst: textmate("typst", {
    closeBrackets: { brackets: [...typstPairs, "*", "_"], before },
    commentTokens: { line: "//", block: { open: "/*", close: "*/" } },
  }),
  latex: textmate("latex", {
    closeBrackets: { brackets, before },
    commentTokens: { line: "%" },
  }),
};

function inComment(state: EditorState, pos: number) {
  const token = syntaxTree(state).topNode.childBefore(pos);
  return token?.name === "blockComment" || (token?.name === "comment" && pos <= token.to);
}

function escaped(state: EditorState, pos: number) {
  let start = pos;
  while (start && state.sliceDoc(start - 1, start) === "\\") start--;
  return (pos - start) % 2 === 1;
}

// Override the language defaults at literal positions, including escaped
// dollar signs. Keep the built-in handler for selection wrapping and undo.
const pairingContext = EditorState.languageData.of((state, pos) => {
  if (escaped(state, pos) || inComment(state, pos)) return [{ closeBrackets: { brackets: [] } }];
  // Typst emphasis and strong markers are single operators in formulas.
  // Use the stream parser's context so multiline math works as well.
  const token = syntaxTree(state).topNode.childBefore(pos);
  if (token?.name.startsWith("math") || (token?.name === "monospace" && pos < token.to)) {
    return [{ closeBrackets: { brackets: typstPairs, before } }];
  }
  return [];
});

// LaTeX math commands have two-character delimiters. CodeMirror's ordinary
// bracket handler would leave a bare ')' or ']' at the end of the formula.
const commands = new Map([
  ["(", ")"],
  ["[", "]"],
]);
const mathCommands = [
  EditorView.inputHandler.of((view, from, to, char) => {
    const { state } = view;
    if (
      state.readOnly ||
      view.composing ||
      from !== to ||
      char.length !== 1 ||
      !escaped(state, from) ||
      inComment(state, from)
    )
      return false;
    const close = commands.get(char);
    const next = state.sliceDoc(from, from + 2);
    const skip = (char === ")" || char === "]") && next === "\\" + char;
    if (!skip && (!close || (next && !/\s/.test(next[0]) && !before.includes(next[0]))))
      return false;
    view.dispatch({
      changes: skip ? { from, to: from + 2, insert: char } : { from, insert: char + "\\" + close },
      selection: { anchor: from + 1 },
      userEvent: "input.type",
      scrollIntoView: true,
    });
    return true;
  }),
  keymap.of([
    {
      key: "Backspace",
      run(view) {
        const { state } = view;
        const { head, empty } = state.selection.main;
        if (
          !empty ||
          state.readOnly ||
          head < 2 ||
          !escaped(state, head - 1) ||
          inComment(state, head)
        )
          return false;
        const close = commands.get(state.sliceDoc(head - 1, head));
        if (!close || state.sliceDoc(head, head + 2) !== "\\" + close) return false;
        view.dispatch({
          changes: { from: head - 2, to: head + 2 },
          userEvent: "delete.backward",
          scrollIntoView: true,
        });
        return true;
      },
    },
  ]),
];

/** Editing aids only. The Rust parser decides which input can be converted. */
export function grammar(side: Language) {
  return [
    pairingContext,
    modes[side],
    side === "latex" ? mathCommands : [],
    closeBrackets(),
    keymap.of(closeBracketsKeymap),
    bracketMatching(),
  ];
}
