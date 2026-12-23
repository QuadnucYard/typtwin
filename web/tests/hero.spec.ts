import { expect, test } from "@playwright/test";

test("the hero ignores pointers and follows the motion preference", async ({ page }) => {
  await page.goto("./");
  const title = page.getByRole("heading", { name: "Typst to LaTeX and back" });
  await expect(title).toBeVisible();
  const animations = () => title.evaluate((el) => el.getAnimations({ subtree: true }).length);
  await expect.poll(animations).toBe(0);

  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect.poll(animations).toBeGreaterThan(0);
  for (const part of [title.getByText("Typst"), title.locator("svg"), title.getByText("LaTeX")]) {
    await expect(part).toHaveCSS("pointer-events", "none");
  }
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect.poll(animations).toBe(0);
});
