import { test, expect } from "@playwright/test";

for (const theme of ["dark", "light"]) {
  test(`${theme} theme keeps focus and selection visible on a narrow screen`, async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 700 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/ui/jobs");
    await page.evaluate(theme => { document.documentElement.dataset.theme = theme; }, theme);

    const row = page.getByRole("row").filter({ hasText: "Accounts" });
    const box = row.getByRole("checkbox");
    await box.focus();
    await page.keyboard.press("Space");
    await expect(box).toBeChecked();
    await expect(box).toHaveCSS("outline-style", "solid");
    await expect(box).toHaveCSS("outline-width", "2px");
    await expect(page.getByRole("button", { name: "Mark reviewed" })).toHaveCSS("transition-duration", "0s");
    await expect(row).not.toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
    await expect(page.getByRole("table")).toBeInViewport({ ratio: 1 });
    await page.keyboard.press("Space");
    await expect(row).toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
  });
}
