// The sidebar is the publishing allowlist. Files outside it never enter
// the content collection, including when new folders appear under docs/.
export const sections = [
  {
    label: "Guides",
    files: ["guide/playground.md", "guide/converting-files.md"],
  },
  {
    label: "Reference",
    files: [
      "reference/markup.md",
      "reference/math.md",
      "reference/symbols.md",
      "reference/round-trip.md",
      "reference/diagnostics.md",
      "reference/cli.md",
    ],
  },
  {
    label: "Development",
    files: [
      "development/api/rust.md",
      "development/api/wasm.md",
      "development/architecture/overview.md",
      "development/testing.md",
    ],
  },
];

function slug(file: string) {
  return `docs/${file}`.replace(/(\/README)?\.md$/, "");
}

export const sidebar = [
  { slug: "docs", label: "Overview" },
  ...sections.map(({ label, files }) => ({ label, items: files.map(slug) })),
];

export const pages = new Map(
  ["README.md", ...sections.flatMap(({ files }) => files)].map((file) => [
    `docs/${file}`,
    slug(file),
  ]),
);
