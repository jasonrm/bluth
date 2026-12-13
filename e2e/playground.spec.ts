import { expect, test } from "@playwright/test";

test("scrolling examples selects a file without moving its scroll position", async ({ page }) => {
  await page.goto("/ui/gallery");
  const current = page.locator("nav a[aria-current=location]");
  const code = page.locator(".gallery-file:not([hidden]) pre");
  await expect(current).toHaveText("Foundations");
  await page.locator("#forms").evaluate(section => section.scrollIntoView());
  await expect(current).toHaveText("Forms");
  await expect(code).toContainText("struct Report");
  await expect.poll(() => code.evaluate(pre => pre.scrollTop)).toBe(0);
  await page.evaluate(() => scrollBy(0, 100));
  await page.waitForFunction(() => document.querySelector("#forms")!.getBoundingClientRect().top < 0);
  await expect(code).toHaveJSProperty("scrollTop", 0);
  const y = await page.evaluate(() => scrollY);
  await code.evaluate(pre => pre.scrollTop = 60);
  expect(await page.evaluate(() => scrollY)).toBe(y);
  await page.evaluate(() => scrollBy(0, 60));
  await expect.poll(() => page.evaluate(() => scrollY)).toBe(y + 60);
  await expect(code).toHaveJSProperty("scrollTop", 60);
  await page.locator("#overlays").evaluate(section => section.scrollIntoView());
  await expect(current).toHaveText("Overlays");
  await expect(code).toContainText("struct Details");
  await expect(code).toHaveJSProperty("scrollTop", 0);
  await page.locator("#forms").evaluate(section => section.scrollIntoView());
  await expect(current).toHaveText("Forms");
  await expect(code).toHaveJSProperty("scrollTop", 60);
  await page.evaluate(() => scrollTo(0, document.body.scrollHeight));
  await expect(current).toHaveText("Applications");
  await expect(page.locator(".gallery-file h2:visible")).toHaveText("applications.rs");
  await expect(page).toHaveURL(/\/ui\/gallery$/);
});

test("fragment navigation and reload do not frame the whole example", async ({ page }) => {
  await page.goto("/ui/gallery#overlays");
  await expect(page.locator("#overlays")).toBeFocused();
  await expect(page.locator("#overlays")).toHaveCSS("outline-style", "none");
  await page.reload();
  await expect(page.locator("nav a[aria-current=location]")).toHaveText("Overlays");
  await page.locator("#overlays").focus();
  await expect(page.locator("#overlays")).toHaveCSS("outline-style", "none");
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Options", exact: true })).toBeFocused();
});

test("expanding an earlier example updates the rail and file without a scroll event", async ({ page }) => {
  await page.goto("/ui/gallery#address");
  const current = page.locator("nav a[aria-current=location]");
  await expect(current).toHaveText("Mailing address");
  const position = await page.evaluate(() => {
    document.documentElement.style.overflowAnchor = "none";
    document.querySelector<HTMLDetailsElement>("#forms details")!.open = true;
    return scrollY;
  });
  await expect(current).toHaveText("Forms");
  await expect(page.locator(".gallery-file h2:visible")).toHaveText("forms.rs");
  expect(await page.evaluate(() => scrollY)).toBe(position);
});

test("first tooltip waits, follows the pointer, and warms only its toolbar", async ({ page }) => {
  await page.goto("/ui/gallery#playground");
  const tools = page.getByRole("toolbar");
  const bold = tools.getByRole("button", { name: "Bold" });
  const italic = tools.getByRole("button", { name: "Italic" });
  const hint = tools.locator('[role="tooltip"]').first();
  await bold.hover({ position: { x: 6, y: 12 } });
  await expect(hint).toHaveCSS("transition-duration", "0.5s");
  await expect(hint).toHaveCSS("opacity", "1");
  const before = await hint.boundingBox();
  await bold.hover({ position: { x: 20, y: 14 } });
  expect((await hint.boundingBox())!.x).toBeCloseTo(before!.x + 14);
  await italic.hover();
  const next = tools.getByRole("tooltip", { name: "Italic" });
  await expect(next).toHaveCSS("transition-duration", "0s");
  await expect(next).toHaveCSS("opacity", "1");
  await page.keyboard.press("Escape");
  await expect(next).toBeHidden();
  await page.mouse.move(0, 0);
  await bold.hover();
  await expect(hint).toHaveCSS("transition-duration", "0.5s");
});

test("tools support keyboard navigation; the card and pill update the report", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 780 });
  await page.goto("/ui/gallery#playground");
  const tools = page.getByRole("toolbar");
  const bold = tools.getByRole("button", { name: "Bold" });
  await bold.focus();
  await page.keyboard.press("Space");
  await expect(bold).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("ArrowRight");
  await expect(tools.getByRole("button", { name: "Italic" })).toBeFocused();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Tab");
  const note = page.getByRole("textbox", { name: "Report note" });
  await expect(note).toBeFocused();
  await expect(note).toHaveCSS("font-style", "italic");
  await expect(note).toHaveCSS("font-weight", "700");
  await expect(note).toHaveValue("The weekly report is ready.");
  await note.fill("Ready to publish");
  await page.getByText("Include replies", { exact: true }).click();
  await expect(page.getByRole("checkbox", { name: /Comments/ })).toBeChecked();
  const approve = page.getByRole("button", { name: "Approve", exact: true });
  const rect = await approve.boundingBox();
  const icon = await approve.locator("svg").boundingBox();
  expect(icon!.x - rect!.x).toBeCloseTo((rect!.height - icon!.height) / 2, 1);
  await approve.click();
  await expect(approve).toHaveAttribute("aria-pressed", "true");
  const receipt = page.locator("#playground").getByRole("status");
  await expect(receipt).toContainText("Ready to publish");
  await expect(receipt).toContainText("With comments");
  await expect(page.locator(".bui-skeleton").first()).toBeHidden();
  expect(await page.evaluate(() => document.body.scrollWidth)).toBe(320);
});

test("punched options reuse native checkbox labels without changing ordinary fields", async ({ page }) => {
  await page.goto("/ui/gallery#playground");
  const link = page.getByRole("link", { name: "Download punched.rs" });
  await expect(link).toHaveAttribute("download", "punched.rs");
  const recipe = await page.request.get((await link.getAttribute("href"))!);
  expect(recipe.ok()).toBe(true);
  expect(await recipe.text()).toContain("pub const RULES:");
  const charts = page.getByRole("checkbox", { name: /Charts/ });
  const comments = page.getByRole("checkbox", { name: /Comments/ });
  await expect(charts).toBeChecked();
  await page.getByText("Include trends", { exact: true }).click();
  await expect(charts).not.toBeChecked();
  await charts.focus();
  await page.keyboard.press("Tab");
  await expect(comments).toBeFocused();
  await expect(page.locator("label.punched").last()).toHaveCSS("outline-style", "solid");
  await page.keyboard.press("Space");
  await expect(comments).toBeChecked();
  const shape = await comments.evaluate(input => {
    const panel = getComputedStyle(input.nextElementSibling!);
    return panel.maskImage.includes("radial-gradient") || panel.getPropertyValue("border-shape").includes("polygon");
  });
  expect(shape).toBe(true);
  await page.locator("#forms summary").filter({ hasText: "Compare input types" }).click();
  const plain = page.getByRole("checkbox", { name: "Include column headings" });
  await expect(plain).not.toHaveCSS("appearance", "none");
  await expect(plain).toHaveCSS("position", "static");
});

test("skeletons share viewport geometry and respect reduced motion", async ({ page }) => {
  await page.goto("/ui/gallery#playground");
  await page.emulateMedia({ reducedMotion: "reduce" });
  const bars = page.locator("#playground .bui-skeleton");
  await expect(bars).toHaveCount(3);
  await expect(bars.first()).toHaveCSS("animation-name", "none");
  await page.emulateMedia({ reducedMotion: "no-preference" });
  for (const bar of await bars.all()) {
    await expect(bar).toHaveCSS("animation-name", "bui-shimmer");
    await expect(bar).toHaveCSS("animation-duration", "1.6s");
    await expect(bar).toHaveCSS("background-attachment", "fixed");
    await expect(bar).toHaveCSS("background-size", page.viewportSize()!.width + "px 100%");
  }
});
