import { test, expect } from "@playwright/test";

test("each sheet width works on both sides, with independent popovers", async ({ page }) => {
  await page.goto("/ui/gallery#overlays");
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  const open = button("Open sheet");
  const placement = button("Placement");
  await button("Options").click();
  await page.getByRole("switch", { name: "Export alerts" }).click();
  await placement.click();
  await expect(button("Options")).toHaveAttribute("aria-expanded", "false");
  const left = page.getByRole("switch", { name: "Open from left" });
  await left.press("Escape");
  await expect(placement).toBeFocused();

  const viewport = page.viewportSize()!.width;
  for (const side of ["right", "left"]) {
    if (side === "left") {
      await placement.click();
      await left.click();
      await placement.click();
    }
    for (const [size, width] of [["sm", 352], ["md", 512], ["lg", 704], ["full", viewport]] as const) {
      await page.getByLabel("Sheet width").selectOption(size);
      await open.click();
      const sheet = page.locator("#details > div");
      await expect(button("Close")).toBeFocused();
      await expect(sheet).toHaveCSS("width", width + "px");
      expect((await sheet.boundingBox())!.x).toBe(side === "left" ? 0 : viewport - width);
      await expect(page.getByRole("switch", { name: "Export alerts" })).toBeChecked();
      if (size === "sm") {
        await page.mouse.click(side === "left" ? viewport - 10 : 10, 100);
      } else {
        await button("Close").click();
      }
      await expect(open).toBeFocused();
    }
  }
});

test("nested command cancellation and activation each restore exactly one focus layer", async ({ page }) => {
  await page.setViewportSize({ width: 560, height: 300 });
  await page.goto("/ui/gallery#overlays");
  const open = page.getByRole("button", { name: "Open sheet" });
  await open.click();
  const sheet = page.locator("#details");
  const commands = sheet.getByRole("button", { name: "Alert commands" });
  await expect(commands).toBeInViewport({ ratio: 1 });
  await sheet.getByText("Expiring").scrollIntoViewIfNeeded();
  await expect(commands).toBeInViewport({ ratio: 1 });
  await expect(page.locator("html")).toHaveCSS("overflow-y", "hidden");
  await commands.click();
  const panel = page.locator("#export-commands");
  const search = panel.getByRole("searchbox");
  await expect(search).toBeFocused();
  await search.fill("missing");
  await expect(panel.getByRole("status")).toHaveText("No matching commands");
  await search.press("Escape");
  await expect(commands).toBeFocused();
  await commands.click();
  await expect(search).toHaveValue("");
  await search.fill("schedule");
  await expect(panel.getByRole("button")).toBeDisabled();
  await search.press("Enter");
  await expect(search).toBeFocused();
  await search.fill("alerts");
  await search.press("ArrowDown");
  await expect(panel.getByRole("button", { name: "Enable alerts" })).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(panel.getByRole("button", { name: "Disable alerts" })).toBeFocused();
  await page.keyboard.press("Home");
  await page.keyboard.press("Enter");
  await expect(commands).toBeFocused();
  await expect(sheet.getByRole("switch")).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(open).toBeFocused();
  await expect(page.locator("html")).not.toHaveCSS("overflow-y", "hidden");
});

test("section links follow direct navigation and browser history", async ({ page }) => {
  await page.goto("/ui/gallery#navigation");
  const current = page.locator("nav a[aria-current=location]");
  await expect(current).toHaveText("Navigation");
  await page.locator("#navigation").getByRole("link", { name: "Forms" }).click();
  await expect(current).toHaveText("Forms");
  await expect(page.locator("#forms")).toBeFocused();
  await page.goBack();
  await expect(current).toHaveText("Navigation");
});

test("repeat exports update one visible notification without stealing focus", async ({ page }) => {
  await page.goto("/ui/gallery#feedback");
  const action = page.getByRole("button", { name: "Simulate export" });
  const notification = page.locator("#export-toast");
  await expect(notification).toHaveRole("status");
  await expect(notification).toHaveAttribute("aria-live", "polite");
  await expect(notification).toBeEmpty();
  const slot = await notification.elementHandle();
  await action.click();
  await expect(notification).toContainText("Export complete.");
  await action.click();
  await expect(notification).toContainText("Export 2 complete.");
  await expect(action).toBeFocused();
  await notification.getByRole("button", { name: "Dismiss" }).click();
  await expect(notification).toBeEmpty();
  expect(await slot!.evaluate(node => node.isConnected)).toBe(true);
});

test("a pending review protects its selection while progress continues", async ({ page }) => {
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  await page.route("**/jobs/review/true", async route => {
    await gate;
    await route.continue();
  });
  await page.goto("/ui/jobs");
  const row = page.getByRole("row").filter({ hasText: "Accounts" });
  const progress = row.getByRole("cell").nth(3);
  await row.getByRole("checkbox").check();
  await page.getByRole("button", { name: "Mark reviewed" }).click();
  const other = page.getByRole("checkbox", { name: "Billing" });
  try {
    await expect(other).toBeDisabled();
    await expect(page.getByRole("button", { name: "Reopen" })).toBeDisabled();
    await expect(progress).not.toHaveText(await progress.innerText());
  } finally {
    release();
  }
  await expect(row).toContainText("Reviewed");
  await expect(other).toBeEnabled();
  await other.check();
  await expect(page.getByText("1 selected")).toBeVisible();
});
