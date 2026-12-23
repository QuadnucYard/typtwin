import { globSync } from "node:fs";

import { expect, test } from "@playwright/test";

import { pages } from "../src/docs/navigation";

test("publish and index only guides, reference and developer documentation", async ({
  request,
}) => {
  const sources = globSync("docs/{guide,reference,development}/**/*.md", { cwd: ".." });
  expect(new Set(pages.keys())).toEqual(new Set(["docs/README.md", ...sources]));
  const expected = [...pages.values()].map((slug) => `${slug}/index.html`);
  expect(new Set(globSync("docs/**/*.html", { cwd: "dist" }))).toEqual(new Set(expected));
  const index = await request.get("pagefind/pagefind-entry.json");
  expect(await index.json()).toMatchObject({ languages: { en: { page_count: expected.length } } });
  expect((await request.get("docs/internal/")).status()).toBe(404);
});

test("documentation links resolve to published pages and heading anchors", async ({ page }) => {
  await page.goto("docs/");
  const broken = await page.evaluate(
    async (slugs) => {
      const root = new URL("../", location.href);
      const docs = new Map<string, Document>();
      await Promise.all(
        ["", ...slugs].map(async (slug) => {
          const url = new URL(slug, root);
          const response = await fetch(url);
          if (!response.ok) throw new Error(`Failed to load ${url.href}`);
          docs.set(
            url.pathname,
            new DOMParser().parseFromString(await response.text(), "text/html"),
          );
        }),
      );

      const failures = [];
      for (const [path, doc] of docs) {
        for (const link of doc.links) {
          const href = link.getAttribute("href")!;
          const url = new URL(href, new URL(path, root));
          if (url.origin !== root.origin && !url.pathname.includes("/docs/internal/")) continue;
          const target = docs.get(url.pathname);
          const id = decodeURIComponent(url.hash.slice(1));
          if (!target || (id && id !== "top" && !target.getElementById(id))) {
            failures.push(`${path} → ${href}`);
          }
        }
      }
      return failures;
    },
    [...pages.values()].map((slug) => `${slug}/`),
  );
  expect(broken).toEqual([]);
});

test("navigate from the homepage, search developer docs and return to the playground", async ({
  page,
}) => {
  await page.goto("./");
  await page.getByRole("link", { name: "Docs" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("typtwin documentation");
  await expect(page.getByText("Internal records")).toHaveCount(0);
  await page.getByRole("button", { name: "Search" }).click();
  const search = page.getByRole("dialog");
  await search.getByRole("textbox").fill("dependency graph");
  await search.getByRole("link", { name: "Dependency graph", exact: true }).click();
  await expect(page.locator(".diagram svg")).toBeVisible();
  await page.getByRole("link", { name: "Playground", exact: true }).click();
  await expect(page.getByRole("textbox", { name: "Typst source" })).toBeVisible();
});
