import { test, expect } from "@playwright/test";

test("one scoped density override sizes a field and its action together", async ({ page }) => {
  await page.goto("/ui");
  const email = page.getByRole("textbox", { name: "Email" });
  const review = page.getByRole("button", { name: "Review settings" });
  const options = page.getByRole("button", { name: "Options" });
  await expect(email).toHaveCSS("height", "36px");
  await expect(review).toHaveCSS("height", "36px");
  await email.evaluate(input => input.parentElement!.parentElement!.style.setProperty("--bui-height-md", "3rem"));
  await expect(email).toHaveCSS("height", "48px");
  await expect(review).toHaveCSS("height", "48px");
  await expect(options).toHaveCSS("height", "36px");
});

test.describe("touch layouts", () => {
  test.use({ hasTouch: true, viewport: { width: 320, height: 560 } });

  test("a wrapped end-aligned popover stays reachable", async ({ page }) => {
    await page.goto("/ui");
    const trigger = page.getByRole("button", { name: "Options" });
    await expect(trigger).toHaveCSS("height", "44px");
    await expect(page.getByRole("textbox", { name: "Email" })).toHaveCSS("height", "44px");
    // Force the action onto its own line even with narrower system fonts.
    await page.locator("h2").evaluate(title => { title.style.width = "220px"; });
    // Exercise inline collision handling even when the host aligns actions left.
    await trigger.evaluate(button => { button.parentElement!.parentElement!.style.marginLeft = "0"; });
    await trigger.tap();
    const toggle = page.getByRole("switch");
    await expect(toggle).toBeInViewport({ ratio: 1 });
    await toggle.tap();
    await expect(toggle).toHaveAttribute("aria-checked", "true");
  });

  test("jobs fit without horizontal scrolling and bulk actions stay together", async ({ page }) => {
    await page.goto("/ui/jobs");
    await expect(page.getByRole("table")).toBeInViewport({ ratio: 1 });
    const review = await page.getByRole("button", { name: "Mark reviewed" }).boundingBox();
    const reopen = await page.getByRole("button", { name: "Reopen" }).boundingBox();
    expect(review!.y).toBe(reopen!.y);
    expect(review!.height).toBe(44);
  });

  test("a short confirmation keeps both actions visible in landscape", async ({ page }) => {
    await page.setViewportSize({ width: 720, height: 280 });
    await page.goto("/ui/subscriptions");
    await page.getByRole("button", { name: "Pause" }).first().tap();
    const dialog = page.getByRole("dialog");
    const cancel = dialog.getByRole("button", { name: "Cancel" });
    await expect(cancel).toBeFocused();
    await expect(cancel).toBeInViewport({ ratio: 1 });
    await expect(dialog.getByRole("button", { name: "Pause" })).toBeInViewport({ ratio: 1 });
    await expect(dialog.locator(".bui-modal")).toHaveCSS("width", "416px");
  });
});
