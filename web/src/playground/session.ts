import type {
  ConversionInput,
  ConversionResult,
  FractionStyle,
  Language,
} from "../converter/client";
import { article } from "./sample";

export const languages = { typst: "Typst", latex: "LaTeX" };

interface Session {
  input: ConversionInput;
  peer: string;
  result: ConversionResult | "unavailable" | null;
  mode: "paused" | "configured" | "edited";
}

type Event =
  | { type: "retry" }
  | { type: "edit"; from: Language; source: string }
  | { type: "style"; value: FractionStyle }
  | { type: "drop"; value: boolean }
  | { type: "result"; input: ConversionInput; result: NonNullable<Session["result"]> };

/** The server and visitors who prefer reduced motion get the entire article. */
export function preview(): Session {
  return {
    input: { from: "typst", source: article.typst, fractionStyle: "auto", dropUnsupported: false },
    peer: article.latex,
    result: null,
    mode: "paused",
  };
}

export function textOf(state: Session, side: Language): string {
  return state.input.from === side ? state.input.source : state.peer;
}

/** Keep a stale peer read-only until correcting the draft or resetting it.
 * The untouched preview can always yield to a visitor on either side. */
export function peerLocked({ result, mode }: Session): boolean {
  if (result === null) return mode === "configured" || mode === "edited";
  return (
    result === "unavailable" ||
    !result.ok ||
    result.warnings.some((warning) => warning.code === "W_DROPPED")
  );
}

function submit(state: Session, input: ConversionInput, mode: Session["mode"]): Session {
  const peer = input.from === state.input.from ? state.peer : state.input.source;
  return { input, peer, mode, result: null };
}

export function update(state: Session, event: Event): Session {
  const { input, mode } = state;
  switch (event.type) {
    case "edit":
      if (event.from !== input.from && peerLocked(state)) return state;
      return submit(state, { ...input, from: event.from, source: event.source }, "edited");
    case "style":
    case "drop": {
      // Make the fraction available even if playback hasn't reached it yet.
      // Never complete or overwrite a visitor's own text.
      const edited = mode === "edited";
      const from = edited ? input.from : event.type === "style" ? "latex" : "typst";
      const early = mode === "paused" && !textOf(state, "typst").includes("sqrt(");
      const source = early ? article[from] : textOf(state, from);
      const option =
        event.type === "style" ? { fractionStyle: event.value } : { dropUnsupported: event.value };
      return submit(state, { ...input, ...option, from, source }, edited ? "edited" : "configured");
    }
    case "retry":
      return { ...state, input: { ...input }, result: null };
    case "result": {
      // Each request has a distinct input object even after an undo. Ignore
      // late replies, including failures for a previous edit or option set.
      if (event.input !== input) return state;
      const reply = event.result;
      return {
        ...state,
        result: reply,
        peer: reply !== "unavailable" && reply.ok ? reply.text : state.peer,
      };
    }
  }
}
