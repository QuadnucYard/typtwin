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
