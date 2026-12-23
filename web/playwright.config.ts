import { defineConfig } from "@playwright/test";

const root = "http://127.0.0.1:4392";
const base = process.env.PAGES_BASE || "/";
const baseURL = root + base.replace(/\/?$/, "/");

export default defineConfig({
  testDir: "./tests",
  use: { baseURL, reducedMotion: "reduce" },
  webServer: {
    command: "pnpm run preview --ignore-lock --host 127.0.0.1 --port 4392",
    url: baseURL,
  },
});
