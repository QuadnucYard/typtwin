import { StreamLanguage } from "@codemirror/language";
import { tags } from "@lezer/highlight";
import { createJavaScriptRegexEngine } from "@shikijs/engine-javascript";
import {
  INITIAL,
  Registry,
  type IRawGrammar,
  type IToken,
  type StateStack,
} from "@shikijs/vscode-textmate";
import latex from "tm-grammars/grammars/latex.json";
import tex from "tm-grammars/grammars/tex.json";
import typst from "tm-grammars/grammars/typst.json";

import type { Language } from "../converter/client";

// tm-grammars distributes the output of Tinymist's syntaxes/textmate/main.ts
// and VS Code's LaTeX and TeX grammars. Load only these three, even though
// fenced code in a Typst document can reference dozens of other languages.
// JSON inference adds optional undefined keys to heterogeneous capture maps.
const grammars = [typst, latex, tex] as IRawGrammar[];
const engine = createJavaScriptRegexEngine();
const registry = new Registry({
  onigLib: { createOnigScanner: engine.createScanner, createOnigString: engine.createString },
  loadGrammar: (scope) => grammars.find((grammar) => grammar.scopeName === scope),
});

// Match the most specific TextMate scope first. CodeMirror owns the theme.
const styles = new Map([
  ["comment", "comment"],
  ["comment.block.typst", "blockComment"],
  ["markup.raw", "monospace"],
  ["string.other.raw", "monospace"],
  ["markup.heading", "heading"],
  ["markup.bold", "strong"],
  ["markup.italic", "emphasis"],
  ["markup.underline.link", "link"],
  ["entity.name.section", "heading"],
  ["entity.name.function", "keyword"],
  ["support.function", "keyword"],
  ["constant.other.general.math", "keyword"],
  ["punctuation.definition.string.begin", "keyword"],
  ["punctuation.definition.string.end", "keyword"],
  ["punctuation.math.operator", "operator"],
  ["keyword.operator", "operator"],
  ["keyword", "keyword"],
  ["storage", "keyword"],
  ["constant", "literal"],
  ["string", "string"],
  ["variable", "variableName"],
]);

function styleOf(scopes: string[]) {
  for (let i = scopes.length - 1; i >= 0; i--) {
    let scope = scopes[i];
    while (scope) {
      const style = styles.get(scope);
      if (style) return style;
      const dot = scope.lastIndexOf(".");
      if (dot < 0) break;
      scope = scope.slice(0, dot);
    }
  }
  return null;
}

interface LineState {
  stack: StateStack;
  tokens: IToken[];
  next: number;
}

export function textmate(side: Language, languageData: Record<string, unknown>) {
  const grammar = registry.loadGrammar((side === "typst" ? typst : latex).scopeName)!;
  return StreamLanguage.define<LineState>({
    name: side,
    languageData,
    tokenTable: { math: tags.content, commentEnd: tags.blockComment },
    startState: () => ({ stack: INITIAL, tokens: [], next: 0 }),
    // CodeMirror resumes parsing at a line boundary. Only TextMate's
    // immutable rule stack needs to survive between lines.
    copyState: ({ stack }) => ({ stack, tokens: [], next: 0 }),
    blankLine(state) {
      state.stack = grammar.tokenizeLine("", state.stack).ruleStack;
    },
    token(stream, state) {
      if (stream.sol()) {
        const line = grammar.tokenizeLine(stream.string, state.stack);
        state.stack = line.ruleStack;
        state.tokens = line.tokens;
        state.next = 0;
      }
      const token = state.tokens[state.next++];
      // TextMate includes a virtual newline on some last tokens.
      stream.pos = Math.min(stream.string.length, token.endIndex);
      const { scopes } = token;
      const style = styleOf(scopes);
      // Tinymist scopes the closing delimiter as part of the comment.
      // Only the outermost close returns the next keystroke to the text.
      if (style === "blockComment") {
        const block = "comment.block.typst";
        return stream.current() === "*/" && scopes.indexOf(block) === scopes.lastIndexOf(block)
          ? "commentEnd"
          : style;
      }
      // Keep math context alongside the visual style for Typst pairing.
      // The cursor after the closing dollar is back in markup.
      if (
        style !== "comment" &&
        scopes.includes("markup.math.typst") &&
        !scopes.includes("punctuation.definition.string.end.math.typst")
      )
        return style ? `math ${style}` : "math";
      return style;
    },
  });
}
