import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = new URL("../../", import.meta.url);
const crate = new URL("crates/typtwin-wasm/", root);
execFileSync("wasm-pack", ["build", "--target", "web", "--no-opt", "--", "--locked"], {
  cwd: fileURLToPath(crate),
  stdio: "inherit",
});
