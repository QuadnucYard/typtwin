import { posix, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

import type { RemarkPlugin } from "@astrojs/markdown-remark";
import { renderMermaidSVG } from "beautiful-mermaid";
import type { Root } from "mdast";
import { visit } from "unist-util-visit";

import { github } from "../repository";
import { pages, sections } from "./navigation";

const repoRoot = fileURLToPath(new URL("../../../", import.meta.url));

// The repository's landing page also lists internal records. Keep the
// introduction and only the sections that are in the web navigation.
function filterOverview(tree: Root) {
  let include = true;
  tree.children = tree.children.filter((node) => {
    if (node.type === "heading" && node.depth === 2) {
      const title = node.children[0];
      include = title?.type === "text" && sections.some(({ label }) => label === title.value);
    }
    return include;
  });
}

function diagram(source: string) {
  // A vertical pipeline fits the reading column. Use the same locally
  // hosted font as the article and strip the renderer's Google Fonts import.
  const svg = renderMermaidSVG(source.replace(/^flowchart LR/, "flowchart TD"), {
    font: "Inter Variable",
    bg: "var(--sl-color-bg)",
    fg: "var(--sl-color-white)",
    accent: "var(--sl-color-text-accent)",
    border: "var(--sl-color-accent)",
    padding: 16,
    layerSpacing: 28,
    nodeSpacing: 16,
  }).replace(/@import url\([^)]+\);/g, "");
  return `<div class="diagram" role="region" aria-label="Flowchart" tabindex="0">${svg}</div>`;
}

export const docsMarkdown: RemarkPlugin<[string]> = (base) => (tree, file) => {
  const path = relative(repoRoot, file.path).split(sep).join("/");
  if (!pages.has(path)) return;
  if (path === "docs/README.md") filterOverview(tree);

  visit(tree, "link", (node, index, parent) => {
    if (!parent || index === undefined || /^(?:[a-z]+:|\/|#)/i.test(node.url)) return;
    const [href, hash] = node.url.split("#");
    const target = posix.join(posix.dirname(path), href);
    const anchor = hash ? `#${hash}` : "";
    const slug = pages.get(target);
    if (slug) {
      node.url = `${base}/${slug}/${anchor}`;
    } else if (target.startsWith("docs/") || !github) {
      // Preserve the label without publishing links to internal records
      // or inventing a repository URL in local previews.
      parent.children.splice(index, 1, ...node.children);
      return index;
    } else {
      const kind = target.endsWith("/") ? "tree" : "blob";
      node.url = `${github}/${kind}/${process.env.GITHUB_SHA || "main"}/${target}${anchor}`;
    }
  });

  visit(tree, "code", (node, index, parent) => {
    if (node.lang === "mermaid" && parent && index !== undefined) {
      parent.children[index] = { type: "html", value: diagram(node.value) };
    }
  });
};
