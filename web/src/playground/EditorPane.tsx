import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { diagnosticCount, setDiagnostics, type Diagnostic as Marker } from "@codemirror/lint";
import { Annotation, Compartment, EditorState, Text, Transaction } from "@codemirror/state";
import { Decoration, EditorView, keymap, lineNumbers } from "@codemirror/view";
import { tags } from "@lezer/highlight";
import { Check, Copy, TriangleAlert } from "lucide-react";
import { useEffect, useEffectEvent, useLayoutEffect, useRef, useState } from "react";

import type { Diagnostic, Language } from "../converter/client";
import { grammar } from "./grammar";
import { languages } from "./session";

import css from "./Playground.module.css";

const external = Annotation.define<boolean>();
const presentation = new Compartment();
const caretMark = Decoration.mark({ class: css.caret });
const unwritten = Decoration.mark({ class: css.unwritten, attributes: { "aria-hidden": "true" } });
const firstLetter = Decoration.mark({
  class: css.firstLetter,
  attributes: { "aria-hidden": "true" },
});
const syntax = syntaxHighlighting(
  HighlightStyle.define([
    { tag: [tags.keyword, tags.heading], class: css.token },
    { tag: [tags.variableName, tags.link], class: css.name },
    { tag: [tags.literal, tags.monospace], class: css.literal },
    { tag: tags.operator, class: css.operator },
    { tag: tags.strong, fontWeight: "bold" },
    { tag: tags.emphasis, fontStyle: "italic" },
    { tag: tags.comment, class: css.comment },
  ]),
);

function markers(diagnostics: Diagnostic[], failed: boolean): Marker[] {
  const result: Marker[] = [];
  for (const item of diagnostics) {
    result.push({
      from: item.from,
      to: item.to,
      severity: failed ? "error" : "warning",
      message: `${item.code} · ${item.message}. ${item.help}`,
    });
    if (item.related)
      result.push({
        ...item.related,
        severity: "info",
        message: "First declared here",
      });
  }
  return result;
}

function located(issues: Diagnostic[], text: string) {
  const doc = Text.of(text.split("\n"));
  let cursor = 0;
  let column = 1;
  return issues.map((issue) => {
    const line = doc.lineAt(issue.from);
    // Rust reports warnings in source order. Count Unicode scalars only in
    // the new part of the line, even when several ranges overlap.
    if (cursor < line.from) {
      cursor = line.from;
      column = 1;
    }
    column += Array.from(text.slice(cursor, issue.from)).length;
    cursor = issue.from;
    // The earlier declaration is behind the cursor. Compute its column
    // independently so later primary ranges still advance in source order.
    const related = issue.related;
    const first = related && doc.lineAt(related.from);
    const relatedLocation =
      first && related
        ? `${first.number}:${Array.from(text.slice(first.from, related.from)).length + 1}`
        : undefined;
    return { issue, related, relatedLocation, location: `${line.number}:${column}` };
  });
}

interface Props {
  side: Language;
  text: string;
  copyText: string;
  typing?: { caret: number; end: number };
  followLine?: number;
  lossy: boolean;
  locked: boolean;
  failed: boolean;
  issues?: Diagnostic[];
  onEdit: (source: string) => void;
}

function CopySource({ text, label, locked }: { text: string; label: string; locked: boolean }) {
  const [feedback, setFeedback] = useState("");
  useEffect(() => {
    if (!feedback) return;
    const timer = window.setTimeout(() => setFeedback(""), 1800);
    return () => window.clearTimeout(timer);
  }, [feedback]);

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      setFeedback("Copied");
    } catch {
      setFeedback("Copy failed");
    }
  }

  return (
    <button
      type="button"
      className={css.copy}
      aria-label={`Copy ${label}`}
      title={`Copy ${label}`}
      disabled={locked}
      onClick={() => void copy()}
    >
      <output>{feedback}</output>
      {feedback === "Copied" ? <Check /> : <Copy />}
    </button>
  );
}

export default function EditorPane({
  side,
  text,
  copyText,
  typing,
  followLine,
  locked,
  lossy,
  failed,
  issues,
  onEdit,
}: Props) {
  const host = useRef<HTMLDivElement>(null);
  const editor = useRef<EditorView | null>(null);
  const emit = useEffectEvent(onEdit);
  const label = languages[side];

  useLayoutEffect(() => {
    if (!host.current) return;
    const view = new EditorView({
      parent: host.current,
      extensions: [
        lineNumbers(),
        history(),
        grammar(side),
        keymap.of([...defaultKeymap, ...historyKeymap]),
        EditorView.lineWrapping,
        EditorView.theme({}, { dark: true }),
        syntax,
        presentation.of([]),
        EditorView.updateListener.of((update) => {
          // Generated text must never trigger a conversion back to its source.
          if (update.transactions.some((tr) => tr.docChanged && !tr.annotation(external))) {
            emit(update.state.doc.toString());
          }
        }),
      ],
    });
    editor.current = view;
    return () => {
      editor.current = null;
      view.destroy();
    };
  }, [side]);

  useLayoutEffect(() => {
    const view = editor.current;
    if (!view) return;
    const changed = view.state.doc.toString() !== text;
    const marks = [];
    if (typing) {
      let { caret } = typing;
      if (caret === 0 || text[caret - 1] === "\n") {
        marks.push(firstLetter.range(caret, caret + 1));
        caret++;
      } else {
        marks.push(caretMark.range(caret - 1, caret));
      }
      if (caret < typing.end) marks.push(unwritten.range(caret, typing.end));
    }
    view.dispatch({
      changes: changed ? { from: 0, to: view.state.doc.length, insert: text } : [],
      annotations: [external.of(true), Transaction.addToHistory.of(false)],
      effects: presentation.reconfigure([
        EditorView.contentAttributes.of({
          "aria-label": `${label} source`,
          "aria-readonly": String(locked),
        }),
        EditorState.readOnly.of(locked),
        EditorView.decorations.of(Decoration.set(marks)),
      ]),
    });
    if (issues?.length || diagnosticCount(view.state)) {
      view.dispatch(setDiagnostics(view.state, markers(issues ?? [], failed)));
    }
    if (followLine === undefined) return;
    // Wait for CodeMirror to measure wrapping and restore its scroll anchor.
    // Keep the caret in view without scrolling the page or moving focus.
    const scroll = requestAnimationFrame(() => {
      const row = view.state.doc.line(Math.min(followLine, view.state.doc.lines));
      const block = view.lineBlockAt(row.from);
      const height = view.defaultLineHeight;
      const padding = view.documentPadding.top + view.documentPadding.bottom;
      const offset = block.bottom + padding - view.scrollDOM.clientHeight;
      view.scrollDOM.scrollTop = Math.max(0, Math.ceil(offset / height) * height);
    });
    return () => cancelAnimationFrame(scroll);
  }, [text, typing, followLine, locked, label, issues, failed]);

  function select({ from, to }: Pick<Diagnostic, "from" | "to">) {
    const view = editor.current;
    if (!view) return;
    view.dispatch({ selection: { anchor: from, head: to }, scrollIntoView: true });
    view.focus();
  }

  return (
    <section className={css.pane} data-language={side} aria-label={label}>
      <div className={css.heading}>
        <h3>{label}</h3>
        {locked && failed && <span className={css.outdated}>Outdated</span>}
        {lossy && <span className={css.outdated}>Read-only</span>}
        <CopySource text={copyText} label={label} locked={locked && !lossy} />
      </div>
      <div className={css.host} ref={host} />
      <pre aria-hidden="true" className={css.fallback}>
        {text}
      </pre>
      {issues?.length ? (
        <ul className={css.issues} aria-live="polite">
          {located(issues, text).map(({ issue, location, related, relatedLocation }) => (
            <li key={`${issue.code}-${issue.from}-${issue.to}`}>
              <button type="button" onClick={() => select(issue)}>
                <TriangleAlert />
                <span>
                  <strong>
                    {location} · {issue.code}
                  </strong>{" "}
                  {issue.message}. {issue.help}
                </span>
              </button>
              {related && (
                <div>
                  <button type="button" onClick={() => select(related)}>
                    {relatedLocation} · First declared here
                  </button>
                </div>
              )}
            </li>
          ))}
        </ul>
      ) : null}
    </section>
  );
}
