import type { Language } from "../converter/client";

type Pair = Record<Language, string>;

export const opening: Pair = {
  typst: "= Counting steps\n#let steps = $5$\n",
  latex: "\\section{Counting steps}\n\\newcommand{\\steps}{\\ensuremath{5}}\n",
};

// Hand-authored spellings keep the complete article available for reduced
// motion and the option controls. Playback only takes the current author's
// line from here. The converter supplies the other side of every edit.
const lines = [
  { from: "typst", text: "\nWe start at height $x$." },
  {
    from: "typst",
    text: "We climb $#steps$ steps to $y$.",
    latex: "We climb $\\steps$ steps to $y$.",
  },
  { from: "latex", text: "\n== Mean change", latex: "\n\\subsection{Mean change}" },
  { from: "latex", text: "The average rise per step is" },
  { from: "latex", text: "$abs(x-y) / #steps$.", latex: "$\\frac{\\left|x-y\\right|}{\\steps}$." },
  { from: "typst", text: "\n== The way down", latex: "\n\\subsection{The way down}" },
  { from: "typst", text: "Swap $x$ and $y$." },
  {
    from: "latex",
    text: "The *distance* stays the same.",
    latex: "The \\textbf{distance} stays the same.",
  },
  {
    from: "latex",
    text: "Only the _direction_ changes.",
    latex: "Only the \\emph{direction} changes.",
  },
] as const;

function spelling(line: (typeof lines)[number], side: Language) {
  return side === "latex" && "latex" in line ? line.latex : line.text;
}

function complete(side: Language) {
  return opening[side] + lines.map((line) => spelling(line, side) + "\n").join("");
}

export const article: Pair = { typst: complete("typst"), latex: complete("latex") };

interface Edit {
  from: Language;
  gap?: string;
  replace?: string;
  insert: string;
}

const edits: Edit[] = [
  ...lines.map((line) => {
    const text = spelling(line, line.from);
    return { from: line.from, insert: text.trimStart(), gap: text.startsWith("\n") ? "\n" : "" };
  }),
  { from: "typst", replace: "way down", insert: "descent" },
  { from: "latex", replace: "5", insert: "8" },
  { from: "typst", replace: "Counting steps", insert: "Climbing the tower" },
];

export interface Frame {
  index: number;
  at: number;
  // Negative offsets count the characters still waiting to be erased.
  offset: number;
  priorPeer: string;
}

export function startEdit(pair: Pair, index: number) {
  const { from, replace = "", insert, gap = "" } = edits[index];
  const before = pair[from];
  const at = replace ? before.indexOf(replace) : before.length + gap.length;
  const source = replace ? before.replace(replace, insert) : before + gap + insert + "\n";
  const priorPeer = from === "typst" ? pair.latex : pair.typst;
  const frame: Frame = { index, at, offset: -replace.length, priorPeer };
  return { from, source, frame };
}

export function nextFrame(frame: Frame) {
  const { insert } = edits[frame.index];
  if (frame.offset === insert.length) return;
  return { ...frame, offset: frame.offset + 1 };
}

export function frameDelay({ index, offset }: Frame): number {
  const { insert, replace } = edits[index];
  if (offset === insert.length) {
    if (index === edits.length - 1) return 1800;
    return edits[index + 1].from === edits[index].from ? 160 : 650;
  }
  if (offset === -(replace?.length ?? 0)) return 220;
  if (offset < 0) return 22;
  if (offset === 0) return 130;
  if (insert[offset - 1] === " ") return 45;
  return 18 + (offset % 4) * 4;
}

export function followingEdit(frame: Frame) {
  return (frame.index + 1) % edits.length;
}

/** Animate a single insertion or replacement while retaining its suffix.
 * Only complete edits enter the WASM request, clipboard and undo history. */
export function written(frame: Frame, source: string, peer: string) {
  const { index, at, offset, priorPeer } = frame;
  const { replace = "", insert, gap = "" } = edits[index];
  // Keep the full line in CodeMirror. Replacing the document on every
  // character makes the wrapping estimate jump on long LaTeX commands.
  const text =
    offset < 0 ? source.slice(0, at) + replace + source.slice(at + insert.length) : source;
  const caret = at + Math.abs(offset);
  const end = at + (offset < 0 ? replace.length : insert.length);
  const line = text.slice(0, caret).split("\n").length;
  // Reserve the same row in the other pane until its translation arrives.
  const waiting = replace ? priorPeer : priorPeer + gap + "\n";
  return { text, caret, end, line, peer: offset === insert.length ? peer : waiting };
}
