import { test, expect } from "@playwright/test";

test("deferred rows receive live progress without replacing focused controls", async ({ page }) => {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => { release = resolve; });
  await page.route("**/jobs/page/name/1*", async (route) => {
    await gate;
    await route.continue();
  });
  await page.goto("/ui/jobs");
  await expect(page.locator("#job-results").getByRole("status")).toHaveText("Loading jobs…");
  await expect(page.locator("#job-results .bui-skeleton")).toHaveCount(3);
  release();
  const row = page.getByRole("row").filter({ hasText: "Accounts" });
  const progress = row.getByRole("cell").nth(3);
  const checkbox = row.getByRole("checkbox");
  await checkbox.check();
  await expect(page.locator("#job-results .bui-skeleton")).toHaveCount(0);
  const initial = await progress.innerText();
  await expect(progress).not.toHaveText(initial);
  await expect(checkbox).toBeFocused();
  await expect(checkbox).toBeChecked();
  await expect(page.getByText("1 selected")).toBeVisible();
});

test("selection follows identities through sorting and pagination", async ({ page }) => {
  const requests: string[] = [];
  page.on("request", request => {
    if (request.url().includes("/jobs/page/")) requests.push(request.url());
  });
  await page.goto("/ui/jobs");
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  const select = (name: string) => page.getByRole("checkbox", { name, exact: true });
  const all = select("Select this page");
  const header = page.locator("th[aria-sort]");
  await expect(button("Previous")).toBeDisabled();
  await expect(button("Mark reviewed")).toBeDisabled();
  await expect(header).toHaveText("Job");
  await select("Billing").check();
  await expect(all).toHaveJSProperty("indeterminate", true);
  await button("Next").click();
  await expect(page.getByText("Page 2 of 3")).toBeVisible();
  await expect(all).toHaveJSProperty("indeterminate", false);
  await expect(all).not.toBeChecked();
  await all.check();
  await expect(page.getByText("4 selected")).toBeVisible();
  await all.uncheck();
  await expect(page.getByText("1 selected")).toBeVisible();
  await button("MB").click();
  await expect(header).toHaveText("MB");
  await expect(header).toHaveAttribute("aria-sort", "ascending");
  await expect(page.getByText("Page 1 of 3")).toBeVisible();
  await expect(select("Billing")).toBeChecked();
  await expect(all).toHaveJSProperty("indeterminate", true);
  await button("MB").click();
  await expect(header).toHaveAttribute("aria-sort", "descending");
  await expect(page.locator("tbody tr").first()).toContainText("Documents");
  await button("Next").click();
  await expect(page.getByText("Page 2 of 3")).toBeVisible();
  await button("Next").click();
  await expect(button("Next")).toBeDisabled();
  await expect(page.locator("tbody tr")).toHaveCount(2);
  await expect(select("Billing")).toBeChecked();
  await all.click();
  await expect(all).toBeChecked();
  await expect(page.getByText("2 selected")).toBeVisible();
  for (const url of requests) {
    expect(decodeURIComponent(url)).not.toMatch(/selected|progress|reviewed/);
  }
});

test("bulk changes apply across pages, not to adjacent or previously selected jobs", async ({ page }) => {
  await page.goto("/ui/jobs");
  const first = page.getByRole("row").filter({ hasText: "Accounts" });
  await first.getByRole("checkbox").check();
  await page.getByRole("button", { name: "Next" }).click();
  await expect(page.getByText("Page 2 of 3")).toBeVisible();
  await page.getByLabel("Select this page").check();
  await page.getByRole("button", { name: "Mark reviewed" }).click();
  await expect(page.getByText("Reviewed", { exact: true })).toHaveCount(3);
  await expect(page.getByText("0 selected")).toBeVisible();
  await expect(page.getByRole("button", { name: "Reopen" })).toBeDisabled();
  await page.getByRole("button", { name: "Previous" }).click();
  await expect(first).toContainText("Reviewed");
  await expect(page.getByText("Pending", { exact: true })).toHaveCount(2);
  await first.getByRole("checkbox").check();
  await page.getByRole("button", { name: "Reopen" }).click();
  await expect(first).toContainText("Pending");
  await page.getByRole("button", { name: "Next" }).click();
  await expect(page.getByText("Reviewed", { exact: true })).toHaveCount(3);
});
