import { expect, test } from "@playwright/test";

test("gallery navigation and highlighted Rust sources work on a phone", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 660 });
  await page.goto("/ui/gallery");
  const links = page.getByRole("navigation", { name: "Gallery sections" }).getByRole("link");
  await expect(links).toHaveCount(12);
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

test("mailing fields wrap in reading order and stay local to the gallery", async ({ page }) => {
  await page.goto("/ui/gallery#address");
  const address = page.locator("#address");
  const fields = address.locator("input, select");
  const rows = () => fields.evaluateAll(controls => {
    const tops = controls.map(control => control.getBoundingClientRect().top);
    const lines = [...new Set(tops)];
    return tops.map(top => lines.indexOf(top));
  });
  await expect(page.locator(".gallery-file h2:visible")).toHaveText("address.rs");
  expect(await rows()).toEqual([0, 0, 1, 1, 2, 2, 2, 3]);
  await address.getByText("First name", { exact: true }).click();
  for (const label of ["First name", "Last name", "Street address", "Apt or suite (optional)",
    "City", "State or province", "Postal code"]) {
    await expect(address.getByRole("textbox", { name: label, exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
  }
  const country = address.getByRole("combobox", { name: "Country" });
  await expect(country).toBeFocused();
  await country.selectOption("Canada");
  await address.getByLabel("Street address").fill("120 Example Avenue");
  await address.getByLabel("Postal code").fill("H2X 1Y4");
  await page.setViewportSize({ width: 320, height: 800 });
  expect(await rows()).toEqual([0, 1, 2, 3, 4, 5, 5, 6]);
  await expect(country).toHaveValue("Canada");
  await expect(address.getByLabel("Postal code")).toHaveValue("H2X 1Y4");
  const request = page.waitForRequest("**/ui/gallery/open");
  await page.getByRole("button", { name: "Open sheet" }).click();
  expect((await request).postData()).not.toMatch(/120 Example Avenue|H2X 1Y4|Canada/);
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
