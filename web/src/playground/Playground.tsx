import { Check, CircleAlert } from "lucide-react";
import { useEffect, useLayoutEffect, useReducer, useState } from "react";

import { createConverter } from "../converter/client";
import EditorPane from "./EditorPane";
import { peerLocked, preview, textOf, update } from "./session";

import css from "./Playground.module.css";

export default function Playground() {
  const [state, dispatch] = useReducer(update, undefined, preview);
  const [converter] = useState(createConverter);
  const { input, mode, result } = state;
  const pending = result === null;
  const failed = result === "unavailable" || (result !== null && !result.ok);
  const issues =
    result && result !== "unavailable" ? (result.ok ? result.warnings : result.errors) : undefined;
  const delay = mode === "edited" ? 100 : 0;
  useLayoutEffect(() => () => converter.dispose(), [converter]);
  useEffect(() => {
    const timer = window.setTimeout(() => {
      void converter.convert(input).then(
        (reply) => dispatch({ type: "result", input, result: reply }),
        () => dispatch({ type: "result", input, result: "unavailable" }),
      );
    }, delay);
    return () => window.clearTimeout(timer);
  }, [converter, input, delay]);

  return (
    <section id="playground" aria-label="Playground" className={css.panel}>
      <h2 className={css.preview}>Live preview</h2>
      <div>
        <div className={css.editors}>
          {(["typst", "latex"] as const).map((side) => (
            <EditorPane
              key={side}
              side={side}
              text={textOf(state, side)}
              copyText={textOf(state, side)}
              locked={side !== input.from && peerLocked(state)}
              failed={failed}
              issues={side === input.from ? issues : undefined}
              onEdit={(source) => dispatch({ type: "edit", from: side, source })}
            />
          ))}
        </div>
        <div className={css.toolbar}>
          <output className={css.status} data-failed={failed} aria-live="polite">
            {pending ? (
              "Checking…"
            ) : result === "unavailable" ? (
              <>
                Unavailable
                <button type="button" onClick={() => dispatch({ type: "retry" })}>
                  Retry
                </button>
              </>
            ) : failed ? (
              <>
                <CircleAlert />
                Check input
              </>
            ) : (
              <>
                <Check />
                {issues?.length ? "Verified with warnings" : "Verified"}
              </>
            )}
          </output>
        </div>
      </div>
    </section>
  );
}
