import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { Annotation, Compartment, EditorState, Transaction } from "@codemirror/state";
import { EditorView, keymap, lineNumbers } from "@codemirror/view";
import { useEffectEvent, useLayoutEffect, useRef } from "react";

import type { Language } from "../converter/client";
import { languages } from "./session";

import css from "./Playground.module.css";

const external = Annotation.define<boolean>();
const presentation = new Compartment();
interface Props {
  side: Language;
  text: string;
  locked: boolean;
  onEdit: (source: string) => void;
}

export default function EditorPane({ side, text, locked, onEdit }: Props) {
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

        keymap.of([...defaultKeymap, ...historyKeymap]),
        EditorView.lineWrapping,
        EditorView.theme({}, { dark: true }),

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
    view.dispatch({
      changes: changed ? { from: 0, to: view.state.doc.length, insert: text } : [],
      annotations: [external.of(true), Transaction.addToHistory.of(false)],
      effects: presentation.reconfigure([
        EditorView.contentAttributes.of({
          "aria-label": `${label} source`,
          "aria-readonly": String(locked),
        }),
        EditorState.readOnly.of(locked),
      ]),
    });
  }, [text, locked, label]);

  return (
    <section className={css.pane} data-language={side} aria-label={label}>
      <div className={css.heading}>
        <h3>{label}</h3>
      </div>
      <div className={css.host} ref={host} />
      <pre aria-hidden="true" className={css.fallback}>
        {text}
      </pre>
    </section>
  );
}
