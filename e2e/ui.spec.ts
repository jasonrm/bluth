import { test, expect } from "@playwright/test";

test("a popover owns its trigger, dismissal and focus", async ({ page }) => {
  await page.goto("/ui");
  const trigger = page.getByRole("button", { name: "Options" });
  const toggle = page.getByRole("switch", { name: "Email notifications" });
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await trigger.press("Enter");
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  await page.keyboard.press("Tab");
  await expect(toggle).toBeFocused();
  await toggle.press("Space");
  await expect(toggle).toHaveAttribute("aria-checked", "true");
  await page.keyboard.press("Escape");
  await expect(toggle).toBeHidden();
  await expect(trigger).toBeFocused();
  await trigger.click();
  await expect(toggle).toHaveAttribute("aria-checked", "true");
  await page.getByRole("heading", { name: "Notification settings" }).click();
  await expect(toggle).toBeHidden();
  await trigger.click();
  await toggle.focus();
  await page.keyboard.press("Tab");
  await expect(toggle).toBeHidden();
  await expect(page.getByRole("textbox", { name: "Email" })).toBeFocused();
});

test("a pending request retains focus and ignores repeated activation", async ({ page }) => {
  let requests = 0;
  let release!: () => void;
  const gate = new Promise<void>((resolve) => { release = resolve; });
  await page.route("**/ui/review", async (route) => {
    requests++;
    await gate;
    await route.continue();
  });
  await page.goto("/ui");
  const review = page.getByRole("button", { name: "Review settings" });
  await review.click();
  await expect(review).toHaveAttribute("aria-busy", "true");
  await expect(review).toBeDisabled();
  await expect(review).toBeFocused();
  await page.keyboard.press("Enter");
  release();
  await expect(review).toBeEnabled();
  await expect(review).toHaveAttribute("aria-busy", "false");
  expect(requests).toBe(1);
});

test("a slider and its numeric input share one signal with separate limits", async ({ page }) => {
  await page.goto("/ui");
  const range = page.getByRole("slider", { name: "Days between emails" });
  const number = page.getByRole("spinbutton", { name: "Days between emails" });
  await expect(range).toHaveValue("7");
  await range.press("ArrowRight");
  await expect(number).toHaveValue("8");
  await number.fill("25");
  await expect(range).toHaveValue("14");
  await expect(number).toHaveValue("25");
});

test("server validation and repeated native dialog patches", async ({ page }) => {
  await page.goto("/ui");
  const email = page.getByRole("textbox", { name: "Email" });
  await email.fill("invalid");
  await expect(email).toHaveAttribute("aria-invalid", "true");
  await expect(email).toHaveAccessibleDescription("Enter an email address with a domain.");
  await email.fill("test@example.org");
  await expect(email).toHaveAttribute("aria-invalid", "false");
  const review = page.getByRole("button", { name: "Review settings" });
  const dialog = page.getByRole("dialog", { name: "Review settings" });
  for (const dismissal of ["Escape", "backdrop", "button"]) {
    await review.click();
    await expect(dialog).toContainText("test@example.org");
    await expect(dialog.getByRole("button", { name: "Close" })).toBeFocused();
    if (dismissal === "Escape") await page.keyboard.press("Escape");
    else if (dismissal === "backdrop") await page.mouse.click(5, 5);
    else await dialog.getByRole("button", { name: "Close" }).click();
    await expect(dialog).toBeHidden();
    await expect(review).toBeFocused();
    await expect(review).toBeEnabled();
  }
});
