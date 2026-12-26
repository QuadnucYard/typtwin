import { Check, ChevronDown, CircleAlert, Pause, Play, RotateCcw } from "lucide-react";
import { useEffect, useLayoutEffect, useReducer, useState } from "react";

import { createConverter, type FractionStyle } from "../converter/client";
import EditorPane from "./EditorPane";
import { peerLocked, preview, textOf, update } from "./session";
import { frameDelay, written } from "./typewriter";

import css from "./Playground.module.css";

export default function Playground() {
  const [state, dispatch] = useReducer(update, undefined, preview);
  const [converter] = useState(createConverter);
  const { input, mode, result, frame } = state;
  const playing = mode === "playing";
  const automated = playing || mode === "paused";
  const pending = result === null;
  const failed = result === "unavailable" || (result !== null && !result.ok);
  const issues =
    result && result !== "unavailable" ? (result.ok ? result.warnings : result.errors) : undefined;
  const lossy = issues?.some((issue) => issue.code === "W_DROPPED") ?? false;
  const delay = mode === "edited" ? 100 : 0;
  const writing = frame && !failed ? written(frame, input.source, state.peer) : undefined;
  const interval = frame && playing && !pending && !failed ? frameDelay(frame) : 0;
  const followLine =
    mode === "configured" && !pending
      ? textOf(state, "typst")
          .split("\n")
          .findIndex((line) => line.includes("sqrt(")) + 1
      : writing?.line;

  useLayoutEffect(() => {
    const preference = window.matchMedia("(prefers-reduced-motion: reduce)");
    if (!preference.matches) dispatch({ type: "play" });
    function respectMotion() {
      if (preference.matches) dispatch({ type: "takeover" });
    }
    respectMotion();
    preference.addEventListener("change", respectMotion);
    return () => {
      preference.removeEventListener("change", respectMotion);
      converter.dispose();
    };
  }, [converter]);

  useEffect(() => {
    const timer = window.setTimeout(() => {
      void converter.convert(input).then(
        (reply) => dispatch({ type: "result", input, result: reply }),
        () => dispatch({ type: "result", input, result: "unavailable" }),
      );
    }, delay);
    return () => window.clearTimeout(timer);
  }, [converter, input, delay]);

  useEffect(() => {
    if (!interval) return;
    const timer = window.setInterval(() => {
      if (!document.hidden) dispatch({ type: "advance" });
    }, interval);
    return () => window.clearInterval(timer);
  }, [interval]);

  function takeover() {
    if (frame) dispatch({ type: "takeover" });
  }

  function toggle() {
    if (playing) return dispatch({ type: "pause" });
    if (mode === "edited" && !window.confirm("Replace your edits with the original example?"))
      return;
    dispatch({ type: "play" });
  }

  return (
    <section id="playground" aria-label="Playground" className={css.panel} data-playing={playing}>
      <h2 className={css.preview}>
        <button
          type="button"
          onClick={toggle}
          aria-label={
            playing ? "Pause live preview" : automated ? "Play live preview" : "Replay example"
          }
        >
          {playing ? (
            <Pause fill="currentColor" />
          ) : automated ? (
            <Play fill="currentColor" />
          ) : (
            <RotateCcw />
          )}
          {automated ? "Live preview" : "Replay example"}
        </button>
      </h2>
      <div onPointerDownCapture={takeover} onFocusCapture={takeover}>
        <div className={css.editors}>
          {(["typst", "latex"] as const).map((side) => (
            <EditorPane
              key={side}
              side={side}
              text={
                writing ? (side === input.from ? writing.text : writing.peer) : textOf(state, side)
              }
              copyText={textOf(state, side)}
              locked={side !== input.from && peerLocked(state)}
              typing={side === input.from ? writing : undefined}
              followLine={followLine || undefined}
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
            title="Use LaTeX template macros for absolute values, norms, floors, ceilings and rounding"
          >
            Template macros
            <input
              type="checkbox"
              role="switch"
              aria-checked={input.latexCompat}
              checked={input.latexCompat}
              onChange={(event) => dispatch({ type: "macros", value: event.currentTarget.checked })}
            />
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
          <output
            className={css.status}
            data-failed={failed}
            aria-live={playing && !failed ? "off" : "polite"}
          >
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
