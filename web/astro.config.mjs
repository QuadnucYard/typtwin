import { unified } from "@astrojs/markdown-remark";
import react from "@astrojs/react";
import starlight from "@astrojs/starlight";
import { defineConfig } from "astro/config";

import { docsMarkdown } from "./src/docs/markdown.ts";
import { sidebar } from "./src/docs/navigation.ts";

const base = (process.env.PAGES_BASE || "").replace(/\/$/, "");

export default defineConfig({
  base: base || "/",
  site: process.env.PAGES_ORIGIN || undefined,
  markdown: { processor: unified({ remarkPlugins: [[docsMarkdown, base]] }) },
  integrations: [
    react(),
    starlight({
      title: "typtwin",
      description: "Guides, reference and developer documentation for converting Typst and LaTeX.",
      favicon: "/mark.svg",
      sidebar,
      markdown: { processedDirs: ["../docs"] },
      components: {
        SiteTitle: "./src/components/Brand.astro",
        SocialIcons: "./src/components/DocsLinks.astro",
      },
      customCss: ["./src/styles/docs.css"],
      credits: false,
    }),
  ],
  vite: {
    build: { license: { fileName: "licenses.txt" } },
    worker: { format: "es" },
  },
});
