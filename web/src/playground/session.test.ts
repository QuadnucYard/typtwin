import { expect, test } from "vitest";

import { peerLocked, preview, textOf, update } from "./session";
function verify(state: ReturnType<typeof preview>, text: string) {
  return update(state, {
    type: "result",
    input: state.input,
    result: { ok: true, text, warnings: [] },
  });
}

test("typing cancels playback and late replies cannot overwrite a newer edit", () => {
  const initial = preview();
  const first = update(initial, { type: "edit", from: "latex", source: "$x$" });
  const current = update(first, { type: "edit", from: "latex", source: "$y$" });
  const valid = verify(current, "$y$");

  const stale = update(valid, {
    type: "result",
    input: first.input,
    result: { ok: true, text: "$x$", warnings: [] },
  });
  expect(textOf(stale, "typst")).toBe("$y$");
  expect(textOf(stale, "latex")).toBe("$y$");
  expect(update(stale, { type: "result", input: first.input, result: "unavailable" })).toBe(stale);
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
