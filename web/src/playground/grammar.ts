import type { Language } from "../converter/client";
import { textmate } from "./textmate";
const modes = { typst: textmate("typst", {}), latex: textmate("latex", {}) };
export function grammar(side: Language) {
  return modes[side];
}
