import type { ConversionInput, ConversionResult, Language } from "../converter/client";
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
  return result === "unavailable" || !result.ok;
}

function submit(state: Session, input: ConversionInput, mode: Session["mode"]): Session {
  const peer = input.from === state.input.from ? state.peer : state.input.source;
  return { input, peer, mode, result: null };
}

export function update(state: Session, event: Event): Session {
  const { input } = state;
  switch (event.type) {
    case "edit":
      return submit(state, { ...input, from: event.from, source: event.source }, "edited");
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
