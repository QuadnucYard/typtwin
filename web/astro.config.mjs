import react from "@astrojs/react";
import { defineConfig } from "astro/config";
const base = (process.env.PAGES_BASE || "").replace(/\/$/, "");

export default defineConfig({
  base: base || "/",
  site: process.env.PAGES_ORIGIN || undefined,
  integrations: [react()],
  vite: {
    build: { license: { fileName: "licenses.txt" } },
    worker: { format: "es" },
  },
});
