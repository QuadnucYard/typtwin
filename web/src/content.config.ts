import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

import { docsSchema } from "@astrojs/starlight/schema";
import type { Loader } from "astro/loaders";
import { defineCollection } from "astro:content";

import { pages } from "./docs/navigation";

const loader: Loader = {
  name: "typtwin-docs",
  async load(context) {
    const { config, store, watcher, logger } = context;
    store.clear();
    const reload = new Map<string, () => Promise<void>>();
    for (const [path, id] of pages) {
      const filePath = `../${path}`;
      const fileURL = new URL(filePath, config.root);

      async function loadPage() {
        const source = await readFile(fileURL, "utf8");
        // The repository uses a title and breadcrumbs instead of frontmatter.
        // Starlight renders both of these as part of the page layout.
        const heading = /^# (.+)\r?\n/.exec(source);
        if (!heading) throw new Error(`Missing page title in ${path}`);
        const data = await context.parseData({ id, filePath, data: { title: heading[1] } });
        const body = source.slice(heading[0].length).replace(/^\s*\[Documentation\]\(.*\n/, "");
        const rendered = await context.renderMarkdown(body, { fileURL });
        store.set({ id, filePath, data, rendered });
      }

      await loadPage();
      reload.set(fileURLToPath(fileURL), loadPage);
    }
    watcher?.add([...reload.keys()]);
    watcher?.on("change", (file) => {
      const update = reload.get(file);
      if (update) void update().catch((error) => logger.error(String(error)));
    });
  },
};

export const collections = { docs: defineCollection({ loader, schema: docsSchema() }) };
