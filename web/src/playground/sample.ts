import type { Language } from "../converter/client";
type Pair = Record<Language, string>;
export const article: Pair = {
  typst: "= Counting steps\n\nThe average distance per step is\n$sqrt((x-y)^2) / 5$.\n",
  latex:
    "\\section{Counting steps}\n\nThe average distance per step is\n$\\frac{\\sqrt{(x-y)^{2}}}{5}$.\n",
};
