import { expect, test, type Page, type Locator } from "@playwright/test";

function editors(page: Page) {
  return {
    typst: page.getByRole("textbox", { name: "Typst source" }),
    latex: page.getByRole("textbox", { name: "LaTeX source" }),
  };
}

// Go through CodeMirror's input handling, including its read-only checks.
async function replace(page: Page, pane: Locator, text: string) {
  await pane.focus();
  await pane.press("ControlOrMeta+a");
  await page.keyboard.insertText(text);
}

for (const side of ["typst", "latex"] as const) {
  test(side + " preserves peer colors during debounce and errors", async ({ page }) => {
    await page.clock.install();
    await page.goto("./");
    await expect(page.getByText("Verified", { exact: true })).toBeVisible();
    await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 2000);
    const panes = editors(page);
    const peer = side === "typst" ? panes.latex : panes.typst;
    const token = peer.locator(".cm-line span").first();
    const accent = await token.evaluate((element) => getComputedStyle(element).color);
    expect(accent).not.toBe(await peer.evaluate((element) => getComputedStyle(element).color));
    await replace(page, panes[side], "$x");
    await page.clock.runFor(60);
    await page.keyboard.insertText("+y");
    await page.clock.runFor(99);
    await expect(page.getByText("Checking…")).toBeVisible();
    await expect(peer).toHaveAttribute("aria-readonly", "true");
    await expect(token).toHaveCSS("color", accent);
    await page.clock.runFor(1);
    await expect(page.getByText("Outdated")).toBeVisible();
    await expect(token).toHaveCSS("color", accent);
    await page.keyboard.insertText("$");
    await page.clock.runFor(100);
    await expect(peer).toHaveText("$x+y$");
    await expect(peer).toHaveAttribute("aria-readonly", "false");
    await expect(token).toHaveCSS("color", accent);
  });
}

test("first conversion survives a slow WASM download and both editors work offline", async ({
  page,
  context,
}) => {
  await context.route("**/*.wasm", async (route) => {
    const response = await route.fetch();
    await new Promise((resolve) => setTimeout(resolve, 250));
    await route.fulfill({ response });
  });
  await page.goto("./");
  await expect(page.getByText("Verified", { exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: "Play live preview" })).toBeVisible();
  await context.setOffline(true);
  const { typst, latex } = editors(page);
  await replace(page, typst, "$x / y$");
  await expect(latex).toHaveText("$\\frac{x}{y}$");
  await replace(page, latex, "$\\frac{a+b}{c}$");
  await expect(typst).toHaveText("$frac(a+b, c)$");
  await page.getByLabel("Fraction style").selectOption("slash");
  await expect(typst).toHaveText("$(a+b) / c$");
  await expect(latex).toHaveText("$\\frac{a+b}{c}$");
});

test("template macros, copy and reset protect the visitor's draft", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("./");
  const { typst, latex } = editors(page);
  await replace(page, typst, "$abs(x)$");
  await expect(latex).toHaveText("$\\left|x\\right|$");
  await page.getByRole("switch", { name: "Template macros" }).click();
  await expect(latex).toHaveText("$\\abs{x}$");
  await page.getByRole("button", { name: "Copy LaTeX" }).click();
  await expect(page.getByText("Copied")).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe("$\\abs{x}$");
  page.once("dialog", (dialog) => dialog.dismiss());
  await page.getByRole("button", { name: "Replay example" }).click();
  await expect(typst).toHaveText("$abs(x)$");
});

test("copying an explicitly lossy result leaves the original editable", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("./");
  const { typst, latex } = editors(page);
  const source = "Before #for i in (1, 2) [Hello] After";
  await replace(page, typst, source);
  await expect(page.getByText("Outdated")).toBeVisible();
  const toggle = page.getByRole("switch", { name: "Drop unsupported" });
  await toggle.click();
  await expect(page.getByText("Content dropped")).toBeVisible();
  await expect(page.getByText(/W_DROPPED/)).toBeVisible();
  await expect(latex).toHaveAttribute("aria-readonly", "true");
  await expect(latex).toHaveText("Before  After");
  await page.getByRole("button", { name: "Copy LaTeX" }).click();
  await expect(page.getByText("Copied")).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe("Before  After");
  await expect(typst).toHaveText(source);
  await toggle.click();
  await expect(page.getByText("Outdated")).toBeVisible();
  await expect(page.getByRole("button", { name: "Copy LaTeX" })).toBeDisabled();
});

test("diagnostics select Unicode source ranges and stale results are clearly marked", async ({
  page,
}) => {
  await page.goto("./");
  const { typst, latex } = editors(page);
  await replace(page, typst, "$x$");
  await expect(latex).toHaveText("$x$");
  await replace(page, typst, "π 🌱 #for i in (1, 2) [Hello]");
  await page.getByRole("button", { name: /1:5 · E_UNSUPPORTED/ }).click();
  expect(await page.evaluate(() => window.getSelection()?.toString())).toBe("#for");
  await expect(page.getByText("Outdated")).toBeVisible();
  await expect(page.getByRole("button", { name: "Copy LaTeX" })).toBeDisabled();
  await expect(latex).toHaveAttribute("aria-readonly", "true");
  await expect(latex).toHaveText("$x$");
  await replace(page, typst, "$x/y$");
  await expect(page.getByText("Verified with warnings")).toBeVisible();
  await expect(page.getByText(/W_CANONICAL/)).toBeVisible();
  await expect(latex).toHaveText("$\\frac{x}{y}$");
  await expect(latex).toHaveAttribute("aria-readonly", "false");
});

test("duplicate declarations link to both sites after Unicode text", async ({ page }) => {
  await page.goto("./");
  const { typst } = editors(page);
  await replace(page, typst, "🌱\n#let ship = [A]\n#let ship = [B]");
  for (const name of [/3:6 · E_NAME_COLLISION/, /2:6 · First declared here/]) {
    await page.getByRole("button", { name }).click();
    expect(await page.evaluate(() => window.getSelection()?.toString())).toBe("ship");
  }
});

test("a failed download can be retried", async ({ page, context }) => {
  await context.route("**/*.wasm", (route) => route.abort(), { times: 1 });
  await page.goto("./");
  await page.getByRole("button", { name: "Retry" }).click();
  await expect(page.getByText("Verified", { exact: true })).toBeVisible();
});

test("the typewriter starts at the header, pauses and hands off to LaTeX", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.goto("./");
  const { typst, latex } = editors(page);
  await expect(typst).toContainText("= Counting steps");
  await expect(typst).toContainText("#let steps = $5$");
  await expect(latex).toContainText("\\ensuremath{5}");
  const hidden = typst.locator('.cm-line [aria-hidden="true"]');
  await expect(hidden.first()).toBeAttached();
  await page.getByRole("button", { name: "Pause live preview" }).click();
  const paused = await hidden.allTextContents();
  await page.waitForTimeout(350);
  expect(await hidden.allTextContents()).toEqual(paused);
  await page.getByRole("button", { name: "Play live preview" }).click();
  await expect(latex).toContainText("We climb $\\steps$ steps to $y$.", { timeout: 7500 });
  await expect(latex).toContainText("\\subsection{Mean change}");
  await expect(typst).toContainText("== Mean change");
  // A height estimate that changes on every character used to send the
  // fraction several rows out of view and back within a single keystroke.
  const fraction = latex.locator(".cm-line").filter({ hasText: "\\frac{" });
  await expect(fraction).toBeInViewport();
  const trace = await fraction.evaluate(async (line) => {
    const positions = new Set<number>();
    const prefixes = new Set<string>();
    const stop = performance.now() + 3000;
    while (performance.now() < stop) {
      await new Promise(requestAnimationFrame);
      const rest = line.querySelector('[aria-hidden="true"]');
      if (!rest) break;
      prefixes.add(rest.textContent ?? "");
      positions.add(Math.round(line.getBoundingClientRect().top));
    }
    return { frames: prefixes.size, positions: positions.size };
  });
  expect(trace.frames).toBeGreaterThan(2);
  expect(trace.positions).toBe(1);
  await expect(typst).toContainText("$abs(x-y) / #steps$.");
  await latex.focus();
  await expect(page.getByRole("button", { name: "Play live preview" })).toBeVisible();
  await replace(page, latex, "\\section{My own draft}");
  await expect(typst).toHaveText("= My own draft");
});

test("the sample combines template delimiters with the selected fraction style", async ({
  page,
}) => {
  await page.goto("./");
  const { typst, latex } = editors(page);
  const macros = page.getByRole("switch", { name: "Template macros" });
  await macros.click();
  await expect(latex).toContainText("\\frac{\\abs{x-y}}{\\steps}");
  await page.getByLabel("Fraction style").selectOption("frac");
  await expect(typst).toContainText("frac(abs(x-y), #steps)");
  await macros.click();
  await expect(latex).toContainText("\\frac{\\left|x-y\\right|}{\\steps}");
  await expect(typst).toContainText("frac(abs(x-y), #steps)");
});

test("small screens stack both editors and retain the controls", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 740 });
  await page.goto("./");
  await expect(page.getByText("Verified", { exact: true })).toBeVisible();
  // The document inside each scrollable pane is taller than its viewport.
  const first = await page.getByRole("region", { name: "Typst" }).boundingBox();
  const second = await page.getByRole("region", { name: "LaTeX" }).boundingBox();
  expect(second!.y).toBeGreaterThanOrEqual(first!.y + first!.height);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
  await page.getByLabel("Fraction style").selectOption("frac");
  const formula = editors(page)
    .typst.locator(".cm-line")
    .filter({ hasText: "$frac(abs(x-y), #steps)$" });
  await expect(formula).toBeInViewport();
});

test("desktop editor stretches with the viewport without scaling its text", async ({ page }) => {
  await page.goto("./");
  await expect(page.getByText("Verified", { exact: true })).toBeVisible();
  const editor = editors(page).typst;
  const measure = () =>
    editor.evaluate((element) => {
      const frame = element.closest(".cm-editor")!;
      const rect = frame.getBoundingClientRect();
      return {
        fontSize: getComputedStyle(element).fontSize,
        width: rect.width,
        height: rect.height,
      };
    });

  await page.setViewportSize({ width: 1024, height: 720 });
  const compact = await measure();
  await page.setViewportSize({ width: 1440, height: 900 });
  const wide = await measure();
  expect(wide.fontSize).toBe(compact.fontSize);
  expect(wide.width).toBeGreaterThan(compact.width);
  expect(wide.height).toBeGreaterThan(compact.height);
});
