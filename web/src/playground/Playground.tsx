import { Check, ChevronDown, CircleAlert } from "lucide-react";
import { useEffect, useLayoutEffect, useReducer, useState } from "react";

import { createConverter, type FractionStyle } from "../converter/client";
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
  const lossy = issues?.some((issue) => issue.code === "W_DROPPED") ?? false;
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
              lossy={lossy && side !== input.from}
              failed={failed}
              issues={side === input.from ? issues : undefined}
              onEdit={(source) => dispatch({ type: "edit", from: side, source })}
            />
          ))}
        </div>
        <div className={css.toolbar}>
          <label
            className={css.option}
            title="Choose how fractions are written when generating Typst"
          >
            Fraction style
            <span className={css.select}>
              <select
                value={input.fractionStyle}
                aria-label="Fraction style"
                onChange={(event) =>
                  dispatch({ type: "style", value: event.currentTarget.value as FractionStyle })
                }
              >
                <option value="auto">Auto</option>
                <option value="frac">Frac</option>
                <option value="slash">Slash</option>
              </select>
              <ChevronDown />
            </span>
          </label>
          <label
            className={css.option}
            title="Omit bounded unsupported content with a warning. Keep your original source."
          >
            Drop unsupported
            <input
              type="checkbox"
              role="switch"
              aria-checked={input.dropUnsupported}
              checked={input.dropUnsupported}
              onChange={(event) => dispatch({ type: "drop", value: event.currentTarget.checked })}
            />
          </label>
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
                {lossy ? "Content dropped" : issues?.length ? "Verified with warnings" : "Verified"}
              </>
            )}
          </output>
        </div>
      </div>
    </section>
  );
}
