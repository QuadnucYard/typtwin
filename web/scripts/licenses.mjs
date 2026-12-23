import { appendFile, readFile } from "node:fs/promises";

// Vite collects licenses for JavaScript modules in the client bundle.
// Include the self-hosted fonts and the converter loaded by the worker.
for (const name of [
  "@fontsource-variable/inter",
  "@fontsource-variable/jetbrains-mono",
  "@fontsource-variable/space-grotesk",
  "typtwin-wasm",
]) {
  const license = await readFile(new URL(import.meta.resolve(`${name}/LICENSE`)), "utf8");
  await appendFile("dist/licenses.txt", `\n## ${name}\n\n${license}\n`);
}

// The package license covers the distributor. Each upstream grammar has
// its own notice, with LaTeX and TeX sharing the VS Code entry.
const notice = new URL("./NOTICE", import.meta.resolve("tm-grammars"));
const sections = (await readFile(notice, "utf8")).split(/^=+$/m);
const included = new Set();
for (const file of ["typst.json", "latex.json", "tex.json"]) {
  const section = sections.find((part) =>
    part
      .trimStart()
      .split("\n", 1)[0]
      .split(/[,\s]+/)
      .includes(file),
  );
  if (!section) throw new Error(`Missing grammar notice for ${file}`);
  included.add(section);
}
await appendFile("dist/licenses.txt", `\n## TextMate grammars\n${[...included].join("\n")}`);
