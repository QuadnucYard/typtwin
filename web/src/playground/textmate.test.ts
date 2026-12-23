import { insertBracket } from "@codemirror/autocomplete";
import { ensureSyntaxTree } from "@codemirror/language";
import { EditorState } from "@codemirror/state";
import { getStyleTags, tags } from "@lezer/highlight";
import { expect, test } from "vitest";

import type { Language } from "../converter/client";
import { grammar } from "./grammar";

function editor(side: Language, doc: string) {
  const state = EditorState.create({
    doc,
    selection: { anchor: doc.length },
    extensions: grammar(side),
  });
  ensureSyntaxTree(state, doc.length, 1000);
  return state;
}

function styles(state: EditorState, needle: string) {
  const offset = state.doc.toString().indexOf(needle);
  expect(offset).toBeGreaterThanOrEqual(0);
  const tree = ensureSyntaxTree(state, state.doc.length, 1000)!;
  return getStyleTags(tree.resolveInner(offset, 1))?.tags;
}

test("Tinymist scopes survive nested block comments and edits across lines", () => {
  const state = editor(
    "typst",
    '/* outer\n/* nested */\n\n#let length = 24pt\n*/\n#let label = "// label"',
  );
  expect(styles(state, "length")).toContain(tags.blockComment);
  expect(styles(state, "label")).toContain(tags.variableName);
  expect(styles(state, "// label")).toContain(tags.string);
  const edited = state.update({ changes: { from: 0, to: 2 } }).state;
  expect(styles(edited, "length")).toContain(tags.variableName);
  expect(styles(edited, "24pt")).toContain(tags.literal);
});

test("LaTeX delegates equations to TeX and keeps escaped percent signs out of comments", () => {
  const state = editor("latex", String.raw`\section{Title} \% $\frac{x_1}{2}$ % note`);
  expect(styles(state, "Title")).toContain(tags.heading);
  expect(styles(state, "\\%")).toContain(tags.literal);
  expect(styles(state, "frac")).toContain(tags.keyword);
  expect(styles(state, "_")).toContain(tags.operator);
  expect(styles(state, "note")).toContain(tags.comment);
});

test("pairing follows the grammar through multiline math, raw text and comments", () => {
  expect(insertBracket(editor("typst", "$\nx "), "*")).toBeNull();
  expect(insertBracket(editor("typst", "$\nx\n$ "), "_")?.state.doc.toString()).toBe("$\nx\n$ __");
  expect(insertBracket(editor("typst", "/* comment\ntext "), "(")).toBeNull();
  expect(insertBracket(editor("typst", "/* outer /* nested */\n"), "(")).toBeNull();
  expect(insertBracket(editor("typst", "/* closed */"), "(")?.state.doc.toString()).toBe(
    "/* closed */()",
  );
  const raw = editor("typst", "`raw `").update({ selection: { anchor: 5 } }).state;
  expect(insertBracket(raw, "_")).toBeNull();
});
