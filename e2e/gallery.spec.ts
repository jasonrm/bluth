import { expect, test } from "@playwright/test";

test("gallery navigation and highlighted Rust sources work on a phone", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 660 });
  await page.goto("/ui/gallery");
  const links = page.getByRole("navigation", { name: "Gallery sections" }).getByRole("link");
  await expect(links).toHaveCount(10);
  const pane = page.getByRole("complementary", { name: "Rust source" });
  await expect(pane).toBeHidden();
  const toggle = page.getByRole("switch", { name: "Rust" });
  await toggle.click();
  for (const link of await links.all()) {
    const anchor = (await link.getAttribute("href"))!;
    await link.click();
    const section = page.locator(anchor);
    await expect(section.getByRole("heading", { name: await link.innerText() })).toBeVisible();
    await expect(link).toHaveAttribute("aria-current", "location");
    await expect(pane.locator("h2:visible")).toHaveText(anchor.slice(1) + ".rs");
    await expect(pane.locator("pre:visible")).toContainText("fn preview()");
    expect(await page.evaluate(() => document.body.scrollWidth)).toBe(320);
  }
  await toggle.click();
  await page.getByRole("link", { name: "Live jobs and pagination" }).click();
  await expect(page).toHaveURL(/\/ui\/jobs$/);
});

test("theme and sizing controls preserve the state of independent examples", async ({ page }) => {
  await page.goto("/ui/gallery");
  const publish = page.getByRole("button", { name: "Publish" });
  await publish.click();
  await expect(page.locator("#actions output")).toHaveText("Published");
  await page.getByLabel("Report name").fill("Accounts");
  await page.getByLabel("Format").selectOption("JSON");
  await page.getByRole("switch", { name: "Light mode" }).click();
  await page.getByRole("switch", { name: "Roomy controls" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await expect(publish).toHaveCSS("height", "48px");
  await expect(page.getByLabel("Report name")).toHaveCSS("height", "48px");
  await expect(page.locator("#forms output")).toContainText("AccountsJSON");
  await page.getByLabel("Revenue").check();
  const all = page.getByLabel("Select all exports");
  await expect(all).toHaveJSProperty("indeterminate", true);
  await all.click();
  await expect(page.getByText("2 selected", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Clear selection" }).click();
  await expect(all).not.toBeChecked();
  await expect(page.locator("#actions output")).toHaveText("Published");
});

test("gallery overlays restore focus and a pending export produces a dismissible toast", async ({ page }) => {
  await page.goto("/ui/gallery");
  const open = page.getByRole("button", { name: "Open sheet" });
  await open.click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(open).toBeFocused();
  const action = page.getByRole("button", { name: "Simulate export" });
  await action.click();
  await expect(action).toHaveAttribute("aria-busy", "true");
  await expect(page.getByText("Export complete.", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Dismiss" }).click();
  await expect(page.locator("#export-toast")).toBeEmpty();
});
