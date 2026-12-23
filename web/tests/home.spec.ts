import { expect, test } from "@playwright/test";
test("the heading and brand fit a narrow screen", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 720 });
  await page.goto("./");
  await expect(page.getByRole("heading", { name: "Typst to LaTeX and back" })).toBeVisible();
  await expect(page.getByRole("link", { name: "typtwin home" })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
});
