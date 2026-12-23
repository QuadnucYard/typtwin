import { expect, test } from "@playwright/test";

for (const side of ["Typst", "LaTeX"] as const) {
  test(side + " pairs delimiters, highlights matches and wraps selections", async ({ page }) => {
    await page.goto("./");
    const editor = page.getByRole("textbox", { name: side + " source" });
    await editor.press("ControlOrMeta+a");
    await editor.press("Backspace");
    await page.keyboard.type("({[");
    await expect(editor).toHaveText("({[]})");
    await expect(editor.locator(".cm-matchingBracket")).toHaveCount(2);
    await editor.press("Backspace");
    await expect(editor).toHaveText("({})");
    await page.keyboard.type("x})");
    await expect(editor).toHaveText("({x})");
    await editor.press("ControlOrMeta+a");
    await page.keyboard.type("$");
    await expect(editor).toHaveText("$({x})$");
    expect(await page.evaluate(() => window.getSelection()?.toString())).toBe("({x})");

    await editor.press("ControlOrMeta+a");
    await editor.press("Backspace");
    await page.keyboard.type("$");
    await expect(editor).toHaveText("$$");
    const math = side === "Typst" ? "abs(x)" : "\\frac{x}{y}";
    await page.keyboard.type(math + "$");
    await expect(editor).toHaveText("$" + math + "$");
    await editor.press("ControlOrMeta+/");
    const comment = side === "Typst" ? "//" : "%";
    await expect(editor).toHaveText(comment + " $" + math + "$");
    await editor.press("End");
    await page.keyboard.type(" (");
    await expect(editor).toHaveText(comment + " $" + math + "$ (");
    await editor.press("ControlOrMeta+a");
    await editor.press("Backspace");
    await page.keyboard.type("\\$");
    await expect(editor).toHaveText("\\$");
  });
}

test("Typst pairs strong and emphasis in prose and keeps math operators single", async ({
  page,
}) => {
  await page.goto("./");
  const typst = page.getByRole("textbox", { name: "Typst source" });
  await typst.press("ControlOrMeta+a");
  await typst.press("Backspace");
  await page.keyboard.type("*");
  await expect(typst).toHaveText("**");
  await typst.press("Backspace");
  await expect(typst).toHaveText("");
  await page.keyboard.type("*bold* and _");
  await expect(typst).toHaveText("*bold* and __");
  await page.keyboard.type("italic_");
  await expect(typst).toHaveText("*bold* and _italic_");
  await expect(page.getByRole("textbox", { name: "LaTeX source" })).toHaveText(
    "\\textbf{bold} and \\emph{italic}",
  );
  await typst.press("ControlOrMeta+a");
  await page.keyboard.type("*");
  await expect(typst).toHaveText("**bold* and _italic_*");
  await typst.press("ControlOrMeta+a");
  await typst.press("Backspace");
  await page.keyboard.type("$x_1 * y$");
  await expect(typst).toHaveText("$x_1 * y$");
  await page.keyboard.type(" \\* \\_");
  await expect(typst).toHaveText("$x_1 * y$ \\* \\_");
});

test("LaTeX pairs both parts of math commands", async ({ page }) => {
  await page.goto("./");
  const latex = page.getByRole("textbox", { name: "LaTeX source" });
  await latex.press("ControlOrMeta+a");
  await latex.press("Backspace");
  await page.keyboard.type("\\[");
  await expect(latex).toHaveText("\\[\\]");
  await latex.press("Backspace");
  await expect(latex).toHaveText("");
  await page.keyboard.type("\\(");
  await expect(latex).toHaveText("\\(\\)");
  await page.keyboard.type("\\frac{x}{y}\\)");
  await expect(latex).toHaveText("\\(\\frac{x}{y}\\)");
});
