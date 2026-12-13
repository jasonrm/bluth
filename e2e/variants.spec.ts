import { expect, test } from "@playwright/test";

test("keyboard users can activate every size and skip the disabled action", async ({ page }) => {
  await page.goto("/ui/gallery#actions");
  const actions = page.locator("#actions");
  const buttons = actions.getByRole("button");
  await expect(buttons).toHaveCount(7);
  await expect(buttons.last()).toBeDisabled();
  await actions.getByRole("button", { name: "Archive" }).focus();
  await page.keyboard.press("Tab");
  const summary = actions.locator("summary").filter({ hasText: "Compare button sizes" });
  await expect(summary).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(buttons).toHaveCount(12);
  for (const name of ["Extra small", "Small", "Medium", "Large", "Reset draft"]) {
    await page.keyboard.press("Tab");
    const button = actions.getByRole("button", { name, exact: true });
    await expect(button).toBeFocused();
    await expect(button).toHaveCSS("outline-width", "2px");
    await page.keyboard.press("Space");
    await expect(actions.locator("output")).toHaveText(name === "Reset draft" ? "Unpublished" : name);
  }
});

test("input types have names and validation describes rather than renames the field", async ({ page }) => {
  await page.goto("/ui/gallery#forms");
  await page.locator("summary").filter({ hasText: "Compare input types and validation" }).click();
  const fields = page.locator("#forms details").first();
  for (const field of await fields.locator("input, select, textarea").all()) {
    await expect(field).toHaveAccessibleName(/\S/);
  }
  await expect(fields.getByLabel("Password (disabled)")).toBeDisabled();
  const email = fields.locator('input[type="email"]');
  await email.fill("incomplete");
  await expect(email).toHaveAttribute("aria-invalid", "true");
  await expect(email).toHaveAccessibleName("Email");
  await expect(email).toHaveAccessibleDescription("Enter a valid email address.");
  await email.fill("name@example.com");
  await expect(email).toHaveAttribute("aria-invalid", "false");
  await expect(email).toHaveAccessibleDescription("");
  const request = page.waitForRequest("**/ui/gallery/open");
  await page.getByRole("button", { name: "Open sheet" }).click();
  expect((await request).postData()).not.toContain("name@example.com");
});

for (const theme of ["dark", "light"]) {
  test(`${theme} variants meet text contrast and fit narrow screens`, async ({ page }, info) => {
    await page.goto("/ui/gallery");
    if (theme === "light") await page.getByRole("switch", { name: "Light mode" }).click();
    for (const name of ["Compare button sizes", "Compare input types and validation", "Compare alert variants"]) {
      await page.locator("summary").filter({ hasText: name }).click();
    }
    await expect(page.locator("#feedback span.inline-flex")).toHaveCount(7);
    await expect(page.locator("#feedback details[open]").getByRole("status")).toHaveCount(5);
    const samples = page.locator(
      "#actions button:enabled, #feedback span.inline-flex, #feedback details[open] [role=status] > div"
    );
    // The default themes use solid or translucent sRGB surfaces.
    const contrast = await samples.evaluateAll(elements => {
      const rgb = (color: string) => color.match(/[\d.]+/g)!.map(Number);
      const blend = (front: number[], back: number[], alpha = front[3] ?? 1) =>
        back.map((value, i) => value + (front[i] - value) * alpha);
      const luminance = (color: number[]) => color.reduce((sum, channel, i) => {
        const c = channel / 255;
        return sum + [0.2126, 0.7152, 0.0722][i] * (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
      }, 0);
      return elements.map(element => {
        const layers = [];
        for (let node: Element | null = element; node; node = node.parentElement) {
          layers.push(rgb(getComputedStyle(node).backgroundColor));
        }
        const background = layers.reduceRight((back, layer) => blend(layer, back), [255, 255, 255]);
        const style = getComputedStyle(element);
        const foreground = blend(rgb(style.color), background, Number(style.opacity));
        const a = luminance(background) + 0.05;
        const b = luminance(foreground) + 0.05;
        return { label: element.textContent, ratio: Math.max(a, b) / Math.min(a, b) };
      });
    });
    expect(contrast).toHaveLength(28);
    expect(contrast.filter(sample => sample.ratio < 4.5)).toEqual([]);
    for (const width of [1280, 320]) {
      await page.setViewportSize({ width, height: 900 });
      await page.mouse.move(0, 0);
      for (const id of ["actions", "forms", "feedback"]) {
        const section = page.locator("#" + id);
        expect(await section.evaluate(el => el.scrollWidth - el.clientWidth)).toBe(0);
        await info.attach(`${id}-${theme}-${width}`, {
          body: await section.screenshot({ animations: "disabled" }),
          contentType: "image/png",
        });
      }
    }
  });
}
