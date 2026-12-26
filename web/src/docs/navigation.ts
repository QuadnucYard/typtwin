// The sidebar is the publishing allowlist. Files outside it never enter
// the content collection, including when new folders appear under docs/.
export const sections = [
  {
    label: "Guides",
    files: [
      "guide/getting-started.md",
      "guide/playground.md",
      "guide/converting-files.md",
      "guide/customizing-conversion.md",
      "guide/working-with-projects.md",
    ],
  },
  {
    label: "Reference",
    files: [
      "reference/markup.md",
      "reference/math.md",
      "reference/symbols.md",
      "reference/definitions.md",
      "reference/templates.md",
      "reference/round-trip.md",
      "reference/diagnostics.md",
      "reference/cli.md",
      "reference/configuration.md",
    ],
  },
  {
    label: "Development",
    files: [
      "development/README.md",
      "development/contributing.md",
      "development/api/rust.md",
      "development/api/wasm.md",
      "development/architecture/overview.md",
      "development/architecture/source-model.md",
      "development/architecture/translation.md",
      "development/architecture/resolution.md",
      "development/architecture/verification.md",
      "development/architecture/projects.md",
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
