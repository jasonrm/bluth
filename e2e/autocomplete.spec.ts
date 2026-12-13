import { expect, test } from "@playwright/test";

test("local suggestions filter and accept without requests or moving focus", async ({ page }) => {
  const requests: string[] = [];
  page.on("request", request => {
    if (request.method() === "POST") requests.push(request.url());
  });
  await page.goto("/ui/gallery#autocomplete");
  const cabin = page.getByRole("combobox", { name: "Cabin class" });
  const list = page.getByRole("listbox", { name: "Cabin class" });
  await cabin.click();
  await expect(list.getByRole("option")).toHaveCount(4);
  await cabin.fill("ECO");
  await expect(list.getByRole("option")).toHaveText(["Economy", "Premium economy"]);
  await cabin.press("ArrowUp");
  const active = list.getByRole("option", { selected: true });
  await expect(active).toHaveText("Premium economy");
  await expect(cabin).toHaveAttribute("aria-activedescendant", (await active.getAttribute("id"))!);
  await cabin.press("Enter");
  await expect(cabin).toHaveValue("Premium economy");
  await expect(cabin).toBeFocused();
  await expect(cabin).not.toHaveAttribute("aria-activedescendant");
  await expect(cabin).toHaveAttribute("aria-expanded", "false");
  await cabin.fill("bus");
  await cabin.press("Escape");
  await expect(list).toBeHidden();
  await expect(cabin).toHaveValue("bus");
  await cabin.press("ArrowDown");
  await list.getByRole("option", { name: "Business" }).click();
  await expect(cabin).toHaveValue("Business");
  await cabin.fill("first");
  await cabin.press("Tab");
  await expect(list).toBeHidden();
  await expect(page.getByRole("combobox", { name: "Departure airport" })).toBeFocused();
  expect(requests).toEqual([]);
});

test("debounced server matches keep the caret and send only the airport query", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 750 });
  await page.goto("/ui/gallery#autocomplete");
  const queries: unknown[] = [];
  page.on("request", request => {
    if (request.url().endsWith("/airports")) queries.push(request.postDataJSON());
  });
  const input = page.getByRole("combobox", { name: "Departure airport" });
  await input.pressSequentially("Lon");
  const list = page.getByRole("listbox", { name: "Departure airport" });
  await expect(list.getByRole("option")).toHaveCount(3);
  await expect(input).toBeFocused();
  await expect(input).toHaveJSProperty("selectionStart", 3);
  await list.getByText("London Heathrow (LHR)").click();
  await expect(input).toHaveValue("London Heathrow (LHR)");
  await expect(list).toBeHidden();
  await input.fill("nowhere");
  await expect(page.locator("#autocomplete [role=status]")).toContainText(["", "No matches"]);
  await input.fill("sfo");
  await expect(list.getByRole("option")).toHaveText("San Francisco (SFO)");
  await input.press("ArrowDown");
  await input.press("Enter");
  await expect(input).toHaveValue("San Francisco (SFO)");
  expect(queries).toEqual([{ _airport: "Lon" }, { _airport: "nowhere" }, { _airport: "sfo" }]);
  expect(await page.evaluate(() => document.body.scrollWidth)).toBe(320);
});

test("clearing and dismissing while a query is in flight never reopen old matches", async ({ page }) => {
  await page.goto("/ui/gallery#autocomplete");
  const input = page.getByRole("combobox", { name: "Departure airport" });
  for (const key of ["Backspace", "Escape"]) {
    const route = new Promise<import("@playwright/test").Route>(resolve => {
      void page.route("**/ui/gallery/airports", resolve, { times: 1 });
    });
    await input.fill(key === "Escape" ? "SFO" : "L");
    const pending = await route;
    await input.press(key);
    await pending.continue();
    await expect(page.locator("#autocomplete [role=option]").filter({ hasText: key === "Escape" ? "San Francisco" : "London" }).first()).toBeAttached();
    await expect(input).toHaveAttribute("aria-expanded", "false");
    await expect(input).toHaveValue(key === "Escape" ? "SFO" : "");
  }
});

test("failed airport lookups leave the field editable", async ({ page }) => {
  await page.route("**/ui/gallery/airports", route => route.fulfill({ status: 503 }), { times: 1 });
  await page.goto("/ui/gallery#autocomplete");
  const input = page.getByRole("combobox", { name: "Departure airport" });
  await input.fill("tok");
  await expect(page.getByText("Suggestions unavailable")).toBeVisible();
  await input.fill("Tokyo");
  await expect(page.getByRole("option", { name: "Tokyo Narita (NRT)" })).toBeVisible();
});
