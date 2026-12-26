import { readFileSync } from "node:fs";

import init, { convert } from "typtwin-wasm";
import { expect, test } from "vitest";

import { peerLocked, preview, textOf, update } from "./session";
import { article, opening, written } from "./typewriter";

function verify(state: ReturnType<typeof preview>, text: string) {
  return update(state, {
    type: "result",
    input: state.input,
    result: { ok: true, text, warnings: [] },
  });
}

function playCycle() {
  const start = update(preview(), { type: "play" });
  let state = start;
  const authors = [];
  const frames = [];
  for (let i = 0; i < 500; i++) {
    const { input, frame } = state;
    if (!frame) throw new Error("missing preview frame");
    if (!state.result) {
      authors.push(input.from);
      const result = convert(
        input.from,
        input.source,
        input.fractionStyle,
        input.dropUnsupported,
        input.latexCompat,
      );
      if (!result.ok || result.warnings.length) throw new Error(JSON.stringify(result));
      state = update(state, { type: "result", input, result });
    }
    const current = written(frame, input.source, state.peer);
    const shown = current.text.slice(0, current.caret) + current.text.slice(current.end);
    const typst = input.from === "typst" ? shown : current.peer;
    const latex = input.from === "latex" ? shown : current.peer;
    frames.push({ typst, latex });

    state = update(state, { type: "advance" });
    if (state.frame?.index === 0 && frame.index !== 0)
      return { authors, frames, start, next: state };
  }
  throw new Error("the article did not loop");
}

test("the article switches authors, revises earlier lines and loops through verified pairs", async () => {
  const wasm = new URL("./typtwin_wasm_bg.wasm", import.meta.resolve("typtwin-wasm"));
  await init({ module_or_path: readFileSync(wasm) });
  const { authors, frames, start, next } = playCycle();
  expect(update(start, { type: "advance" })).toBe(start);
  expect(next).toEqual(start);
  expect(authors.slice(0, 5)).toEqual(["typst", "typst", "latex", "latex", "latex"]);
  expect(authors.slice(-3)).toEqual(["typst", "latex", "typst"]);
  for (const { typst, latex } of frames) {
    expect(typst.split("\n")).toHaveLength(latex.split("\n").length);
  }
  expect(frames).toContainEqual(article);
  expect(frames.some(({ typst }) => typst.includes("== The way dow\n"))).toBe(true);
  const final = frames.at(-1)!;
  expect(final.typst).toContain("= Climbing the tower\n#let steps = $8$");
  expect(final.latex).toContain("\\section{Climbing the tower}");
  expect(final.latex).toContain("\\ensuremath{8}");
  expect(final.typst).toContain("We climb $#steps$ steps");
  expect(final.latex).toContain("We climb $\\steps$ steps");
  expect(final.latex).toContain("\\subsection{The descent}");
});

test("pause freezes a keystroke and takeover leaves complete editable text", () => {
  const start = update(preview(), { type: "play" });
  const ready = verify(start, opening.latex + "\nWe start at height $x$.\n");
  const typed = update(ready, { type: "advance" });
  expect(typed.input).toBe(ready.input);
  const { text, caret } = written(typed.frame!, typed.input.source, typed.peer);
  expect(text.slice(0, caret)).toBe(opening.typst + "\nW");
  const paused = update(typed, { type: "pause" });
  expect(update(paused, { type: "advance" })).toBe(paused);
  expect(update(paused, { type: "play" })).toEqual(typed);
  const taken = update(paused, { type: "takeover" });
  expect(taken.frame).toBeUndefined();
  expect(textOf(taken, "typst")).toContain("We start at height $x$.");
});

test("typing cancels playback and late replies cannot overwrite a newer edit", () => {
  const initial = preview();
  const first = update(initial, { type: "edit", from: "latex", source: "$x$" });
  const current = update(first, { type: "edit", from: "latex", source: "$y$" });
  const valid = verify(current, "$y$");
  expect(update(valid, { type: "advance" })).toBe(valid);
  const stale = update(valid, {
    type: "result",
    input: first.input,
    result: { ok: true, text: "$x$", warnings: [] },
  });
  expect(textOf(stale, "typst")).toBe("$y$");
  expect(textOf(stale, "latex")).toBe("$y$");
  expect(update(stale, { type: "result", input: first.input, result: "unavailable" })).toBe(stale);
});

test("options demonstrate the target style on the sample and preserve authored text", () => {
  const start = preview();
  const styled = update(start, { type: "style", value: "frac" });
  expect(styled.input.from).toBe("latex");
  expect(styled.input.fractionStyle).toBe("frac");
  const drop = update(verify(styled, "$frac(x, y)$"), { type: "drop", value: true });
  expect(drop.input).toEqual({
    from: "typst",
    source: "$frac(x, y)$",
    fractionStyle: "frac",
    dropUnsupported: true,
    latexCompat: false,
  });
  const authored = update(drop, { type: "edit", from: "typst", source: "$x / y$" });
  const changed = update(authored, { type: "style", value: "auto" });
  expect(changed.input.source).toBe("$x / y$");
  expect(changed.input.from).toBe("typst");
});

test("invalid or unavailable conversions retain the draft and last verified peer", () => {
  const valid = verify(update(preview(), { type: "edit", from: "typst", source: "$x$" }), "$x$");
  const draft = update(valid, { type: "edit", from: "typst", source: "$x" });
  expect(peerLocked(draft)).toBe(true);
  const error = {
    from: 2,
    to: 2,
    code: "E_UNSUPPORTED",
    message: "unsupported syntax",
    help: "check input",
  };
  const failed = update(draft, {
    type: "result",
    input: draft.input,
    result: { ok: false, errors: [error] },
  });
  expect(textOf(failed, "typst")).toBe("$x");
  expect(textOf(failed, "latex")).toBe("$x$");
  expect(peerLocked(failed)).toBe(true);
  const corrected = update(failed, { type: "edit", from: "typst", source: "$y$" });
  expect(peerLocked(verify(corrected, "$y$"))).toBe(false);
  const unavailable = update(draft, { type: "result", input: draft.input, result: "unavailable" });
  expect(peerLocked(unavailable)).toBe(true);
  const retry = update(unavailable, { type: "retry" });
  expect(retry.input).toEqual(draft.input);
  expect(retry.input).not.toBe(draft.input);
  expect(retry.peer).toBe("$x$");
});

test("normalizations leave the authored spelling intact and release a verified peer", () => {
  const draft = update(preview(), { type: "edit", from: "typst", source: "$x/y$" });
  const warning = {
    from: 1,
    to: 4,
    code: "W_CANONICAL",
    message: "fraction returns with slash notation",
    help: "use the selected Typst fraction style for an exact return",
  };
  const state = update(draft, {
    type: "result",
    input: draft.input,
    result: { ok: true, text: "$\\frac{x}{y}$", warnings: [warning] },
  });
  expect(textOf(state, "typst")).toBe("$x/y$");
  expect(textOf(state, "latex")).toBe("$\\frac{x}{y}$");
  expect(state.result).toMatchObject({ warnings: [warning] });
  expect(peerLocked(state)).toBe(false);
});

test("loss keeps the author in control even after the worker succeeds", () => {
  const draft = update(preview(), {
    type: "edit",
    from: "typst",
    source: "#for i in (1, 2) [Hello]",
  });
  const enabled = update(draft, { type: "drop", value: true });
  const result = update(enabled, {
    type: "result",
    input: enabled.input,
    result: {
      ok: true,
      text: "",
      warnings: [
        {
          code: "W_DROPPED",
          from: 0,
          to: enabled.input.source.length,
          message: "omitted",
          help: "keep the source",
        },
      ],
    },
  });
  expect(peerLocked(result)).toBe(true);
  expect(update(result, { type: "edit", from: "latex", source: "lost" })).toBe(result);
  expect(update(result, { type: "drop", value: false }).input.source).toBe(draft.input.source);
});

test("macro syntax preserves the edited side and the independent loss option", () => {
  const draft = update(preview(), { type: "edit", from: "latex", source: "$\\norm{x}$" });
  const macros = update(draft, { type: "macros", value: true });
  expect(macros.input).toEqual({ ...draft.input, latexCompat: true });
  const drop = update(macros, { type: "drop", value: true });
  expect(drop.input).toEqual({ ...macros.input, dropUnsupported: true });
  expect(update(drop, { type: "macros", value: false }).input).toEqual({
    ...draft.input,
    dropUnsupported: true,
  });
});
