import { test, expect, type Page } from "@playwright/test";

interface ShiftEntry {
  value: number;
  sources: string[];
}

interface PageGuard {
  assertClean: () => void;
  resetCls: () => Promise<void>;
  assertZeroCls: (context: string) => Promise<void>;
}

async function attachGuards(page: Page): Promise<PageGuard> {
  const consoleErrors: string[] = [];
  const pageErrors: string[] = [];
  const badResponses: string[] = [];

  page.on("console", (msg) => {
    if (msg.type() === "error") {
      consoleErrors.push(msg.text());
    }
  });
  page.on("pageerror", (err) => {
    pageErrors.push(err.stack ?? err.message);
  });
  page.on("response", (res) => {
    if (res.status() >= 400 && !res.url().endsWith("/favicon.ico")) {
      badResponses.push(`${res.status()} ${res.request().method()} ${res.url()}`);
    }
  });

  await page.addInitScript(() => {
    (window as unknown as { __bluthCls: ShiftEntry[] }).__bluthCls = [];
    const observer = new PerformanceObserver((list) => {
      for (const entry of list.getEntries() as unknown as Array<{
        value: number;
        hadRecentInput: boolean;
        sources?: Array<{ node?: Element }>;
      }>) {
        if (entry.value > 0) {
          const sources = (entry.sources ?? []).map((src) => {
            const node = src.node as (Node & { id?: string; tagName?: string }) | undefined;
            if (!node) return "unknown";
            const id = node.id ? `#${node.id}` : "";
            return `${(node.tagName ?? node.nodeName).toLowerCase()}${id}`;
          });
          (window as unknown as { __bluthCls: ShiftEntry[] }).__bluthCls.push({
            value: entry.value,
            sources,
          });
        }
      }
    });
    observer.observe({ type: "layout-shift", buffered: true });
  });

  return {
    assertClean: () => {
      expect(consoleErrors, "unexpected console.error messages").toEqual([]);
      expect(pageErrors, "unexpected uncaught page errors").toEqual([]);
      expect(badResponses, "unexpected HTTP error responses").toEqual([]);
    },
    resetCls: async () => {
      await page.waitForTimeout(80);
      await page.evaluate(
        () =>
          new Promise<void>((resolve) => {
            requestAnimationFrame(() =>
              requestAnimationFrame(() => {
                (window as unknown as { __bluthCls: ShiftEntry[] }).__bluthCls = [];
                resolve();
              }),
            );
          }),
      );
    },
    assertZeroCls: async (context: string) => {
      await page.waitForTimeout(50);
      const entries = await page.evaluate(
        () => (window as unknown as { __bluthCls: ShiftEntry[] }).__bluthCls,
      );
      const total = entries.reduce((sum, item) => sum + item.value, 0);
      expect(
        total,
        `layout shift detected during ${context}: ${JSON.stringify(entries)}`,
      ).toBeLessThan(0.001);
    },
  };
}

test("home page streams flipboard and renders live components, SVG, routes, and Pretty HTML", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/");

  await expect(page.locator("#ticker-text")).toContainText("Hello World from Bluth", {
    timeout: 10_000,
  });
  await expect(page.locator("#release-51")).toContainText("Auto-escaped: <script>alert(1)</script>");
  await expect(page.locator("#enums")).toContainText("40 compile-fail doctests");
  await expect(page.locator("#contracts svg")).toHaveCount(1);
  const svgRect = await page.locator("#contracts svg rect").boundingBox();
  const svgTick = await page.locator("#contracts svg path").boundingBox();
  const svgText = await page.locator("#contracts svg text").boundingBox();
  expect(svgRect).not.toBeNull();
  expect(svgTick).not.toBeNull();
  expect(svgText).not.toBeNull();
  const svgPadLeft = svgTick!.x - svgRect!.x;
  const svgPadRight = svgRect!.x + svgRect!.width - (svgText!.x + svgText!.width);
  expect(svgPadLeft).toBeGreaterThan(14);
  expect(svgPadRight).toBeGreaterThan(14);
  expect(Math.abs(svgPadLeft - svgPadRight)).toBeLessThan(6);
  await expect(page.locator("#routes")).toContainText("/releases/jasonrm/bluth?tab=notes%20%26%20diff");
  await expect(page.locator("#combinators")).toContainText("fmt::from_fn → 0.42 ms");
  await expect(page.locator("#views")).toContainText("View<AppLayout>");

  // Verify wide viewport layout: side-by-side Rust and HTML panels use the full 1280px viewport
  const panels = page.locator("#structs pre");
  await expect(panels).toHaveCount(2);
  const firstBox = await panels.nth(0).boundingBox();
  const secondBox = await panels.nth(1).boundingBox();
  expect(firstBox).not.toBeNull();
  expect(secondBox).not.toBeNull();
  expect(firstBox!.width).toBeGreaterThan(520);
  expect(secondBox!.width).toBeGreaterThan(520);
  expect(Math.abs(firstBox!.y - secondBox!.y)).toBeLessThan(2);

  // Verify static server-side Rust and HTML syntax highlighting spans & CSS colors
  const rustCode = page.locator("#structs code.language-rust");
  const htmlCode = page.locator("#structs code.language-html");
  await expect(rustCode).toHaveCount(1);
  await expect(htmlCode).toHaveCount(1);
  expect(await rustCode.locator("span").count()).toBeGreaterThan(10);
  expect(await htmlCode.locator("span").count()).toBeGreaterThan(10);

  const rustKeywordColor = await rustCode
    .locator("span.text-purple-400", { hasText: "struct" })
    .first()
    .evaluate((el) => getComputedStyle(el).color);
  const rustBaseColor = await rustCode.evaluate((el) => getComputedStyle(el).color);
  expect(rustKeywordColor).not.toBe(rustBaseColor);

  const htmlTagColor = await htmlCode
    .locator("span.text-rose-400", { hasText: "div" })
    .first()
    .evaluate((el) => getComputedStyle(el).color);
  const htmlBaseColor = await htmlCode.evaluate((el) => getComputedStyle(el).color);
  expect(htmlTagColor).not.toBe(htmlBaseColor);

  // Verify all top-level pages share the exact same outer container geometry
  const homeMain = await page.locator("main#app").boundingBox();
  const homeNav = await page.locator("nav").first().boundingBox();
  expect(homeMain).not.toBeNull();
  expect(homeNav).not.toBeNull();
  for (const path of ["/examples", "/reference", "/examples/inline-card"]) {
    await page.goto(path);
    const mainBox = await page.locator("main#app").boundingBox();
    const navBox = await page.locator("nav").first().boundingBox();
    expect(mainBox!.x).toBe(homeMain!.x);
    expect(mainBox!.width).toBe(homeMain!.width);
    expect(navBox!.x).toBe(homeNav!.x);
    expect(navBox!.width).toBe(homeNav!.width);
    if (path !== "/examples") {
      expect(await page.locator("code.language-rust span").count()).toBeGreaterThan(5);
    }
  }

  guard.assertClean();
});

test("reference page renders complete API tables and interactive playgrounds", async ({ page }) => {
  const guard = await attachGuards(page);
  await page.goto("/reference");

  await expect(page.locator("#attributes tbody tr")).toHaveCount(21);
  await expect(page.locator("#actions")).toContainText("ActionOptions");
  await expect(page.locator("#sse")).toContainText("BroadcastSse");
  await expect(page.locator("#core")).toContainText("SseTranscript");

  // Signals group: computed, bind, @toggleAll, @setAll, @peek
  await page.getByRole("button", { name: "+1 count" }).click();
  await expect(page.locator("#signals")).toContainText("count=3, doubled=6");
  await page.getByRole("button", { name: "Re-read @peek" }).click();
  await expect(page.locator("#signals")).toContainText("trigger=2, peeked count=3");
  await page.getByRole("button", { name: "@setAll false" }).click();
  await expect(page.locator("#signals pre").first()).toContainText('"refFlagA":false');
  await page.getByRole("button", { name: "@toggleAll flags" }).click();
  await expect(page.locator("#signals pre").first()).toContainText('"refFlagA":true');
  await page.getByRole("button", { name: "Reset" }).click();
  await expect(page.locator("#signals")).toContainText("count=0, doubled=0");

  // DOM group: validation and highlight toggle
  await page.getByPlaceholder("you@example.com").fill("not-an-email");
  await page.getByRole("button", { name: "Validate via SSE" }).click();
  await expect(page.locator("#dom")).toContainText("Enter a valid email address");
  await page.getByPlaceholder("you@example.com").fill("dev@bluth.rs");
  await page.getByRole("button", { name: "Validate via SSE" }).click();
  await expect(page.locator("#dom")).not.toContainText("Enter a valid email address");
  await page.getByLabel("Highlight preview").check();
  await expect(page.locator("#dom [data-ref='domPreviewBox']")).toHaveClass(/ring-2/);

  // Events group: init delay, throttled click, once, heartbeat
  await expect(page.locator("#events")).toContainText("init ready: true");
  await page.getByRole("button", { name: "+10 (once)" }).click();
  await expect(page.locator("#events")).toContainText("clicks=10");
  await expect(page.locator("#ref-heartbeat")).toContainText(/^server heartbeat \d+$/);

  // Morphing group: append, delete, lazy intersect
  await page.getByRole("button", { name: "Append card (PatchElements)" }).click();
  await expect(page.locator("#ref-cards")).toContainText("Card #3");
  await page.locator("#ref-card-1").getByRole("button", { name: "Remove" }).click();
  await expect(page.locator("#ref-card-1")).toHaveCount(0);
  await page.locator("#ref-lazy-panel").scrollIntoViewIfNeeded();
  await expect(page.locator("#ref-lazy-panel")).toContainText("Loaded lazily");

  guard.assertClean();
});

test("examples index links all 11 examples and 21 core attributes", async ({ page }) => {
  const guard = await attachGuards(page);
  await page.goto("/examples");
  await expect(page.locator("article")).toHaveCount(11);
  await expect(page.getByText("21 / 21 Core Datastar Attributes Covered")).toBeVisible();
  guard.assertClean();
});

test("inline webhook editor toggles read/edit/save without layout shift", async ({ page }) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/inline-card");
  await guard.resetCls();

  await page.getByRole("button", { name: "Edit Webhook" }).click();
  const nameInput = page.getByLabel("Endpoint Name");
  await expect(nameInput).toBeVisible();
  await expect(nameInput).toHaveValue("Order Events");
  await guard.assertZeroCls("entering edit mode");

  await nameInput.fill("Billing Alerts");
  await page.getByLabel("Delivery Region").selectOption("eu-central-1");
  await page.getByLabel("Target HTTPS URL").fill("https://hooks.bluth.dev/billing");
  await page.getByRole("button", { name: "Save Changes" }).click();

  await expect(page.locator("#ex-webhook-card")).toContainText("Billing Alerts");
  await expect(page.locator("#ex-webhook-card")).toContainText("eu-central-1");
  await expect(page.locator("#ex-webhook-card")).toContainText("https://hooks.bluth.dev/billing");
  await guard.assertZeroCls("saving inline card");

  // Edit and cancel reverts unsaved input without layout shift
  await page.getByRole("button", { name: "Edit Webhook" }).click();
  await page.getByLabel("Endpoint Name").fill("Discarded Draft");
  await page.getByRole("button", { name: "Cancel" }).click();
  await expect(page.locator("#ex-webhook-card")).toContainText("Billing Alerts");
  await expect(page.locator("#ex-webhook-card")).not.toContainText("Discarded Draft");
  await guard.assertZeroCls("canceling inline card edit");

  guard.assertClean();
});

test("feature flag console selects, computes count, and bulk-patches without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/bulk-flags");
  await guard.resetCls();

  const enableBtn = page.getByRole("button", { name: "Enable Selected" });
  const disableBtn = page.getByRole("button", { name: "Disable Selected" });

  await expect(page.getByText("0 selected")).toBeVisible();
  await expect(enableBtn).toBeDisabled();
  await expect(disableBtn).toBeDisabled();

  await page.getByRole("button", { name: "Select All" }).click();
  await expect(page.getByText("4 selected")).toBeVisible();
  await expect(enableBtn).toBeEnabled();
  await expect(disableBtn).toBeEnabled();

  await page.getByRole("button", { name: "Clear" }).click();
  await expect(page.getByText("0 selected")).toBeVisible();
  await expect(enableBtn).toBeDisabled();

  await page.getByRole("button", { name: "Invert" }).click();
  await expect(page.getByText("4 selected")).toBeVisible();
  await expect(enableBtn).toBeEnabled();

  await enableBtn.click();
  await expect(page.getByText("Enabled 4 flag(s).")).toBeVisible();
  await expect(page.getByText("0 selected")).toBeVisible();
  await expect(enableBtn).toBeDisabled();

  await page.locator("#ex-flag-rows tr").nth(2).locator("input[type='checkbox']").check();
  await expect(page.getByText("1 selected")).toBeVisible();
  await disableBtn.click();
  await expect(page.getByText("Disabled 1 flag(s).")).toBeVisible();
  await expect(page.locator("#ex-flag-rows tr").nth(2)).toContainText("Disabled");

  await guard.assertZeroCls("bulk flag interactions");
  guard.assertClean();
});

test("editable rack inventory edits, cancels with Escape, deletes, and restores without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/inventory-table");
  await guard.resetCls();

  // Edit row 1 -> sibling row locked -> Escape cancels even without focusing an input
  await page.locator("#ex-rack-row-1").getByRole("button", { name: "Edit" }).click();
  await expect(page.locator("#ex-rack-row-1 input").first()).toBeVisible();
  await expect(page.locator("#ex-rack-row-2").getByRole("button", { name: "Edit" })).toBeDisabled();
  await page.keyboard.press("Escape");
  await expect(page.locator("#ex-rack-row-1 input")).toHaveCount(0);
  await expect(page.locator("#ex-rack-row-2").getByRole("button", { name: "Edit" })).toBeEnabled();

  // Edit row 2 and save via Save button
  await page.locator("#ex-rack-row-2").getByRole("button", { name: "Edit" }).click();
  await page.locator("#ex-rack-row-2 input").nth(0).fill("api-iad-09");
  await page.locator("#ex-rack-row-2 input").nth(1).fill("Edge Router");
  await page.locator("#ex-rack-row-2").getByRole("button", { name: "Save" }).click();
  await expect(page.locator("#ex-rack-row-2")).toContainText("api-iad-09");
  await expect(page.locator("#ex-rack-row-2")).toContainText("Edge Router");

  // Re-editing row 2 keeps saved values; Save via Enter works; Cancel restores saved values
  await page.locator("#ex-rack-row-2").getByRole("button", { name: "Edit" }).click();
  await expect(page.locator("#ex-rack-row-2 input").nth(0)).toHaveValue("api-iad-09");
  await expect(page.locator("#ex-rack-row-2 input").nth(1)).toHaveValue("Edge Router");
  await page.locator("#ex-rack-row-2 input").nth(0).fill("api-iad-10");
  await page.locator("#ex-rack-row-2 input").nth(0).press("Enter");
  await expect(page.locator("#ex-rack-row-2")).toContainText("api-iad-10");

  await page.locator("#ex-rack-row-2").getByRole("button", { name: "Edit" }).click();
  await page.locator("#ex-rack-row-2 input").nth(0).fill("discarded-host");
  await page.locator("#ex-rack-row-2").getByRole("button", { name: "Cancel" }).click();
  await expect(page.locator("#ex-rack-row-2")).toContainText("api-iad-10");
  await expect(page.locator("#ex-rack-row-2")).not.toContainText("discarded-host");
  await guard.assertZeroCls("rack row edit, cancel, and save");

  // Delete row 3 -> remaining rows stay enabled (busy cleared!), delete row 4, then restore all
  const docY = async () =>
    page.evaluate(() => {
      const pre = document.querySelector("pre");
      return pre ? Math.round(pre.getBoundingClientRect().top + window.scrollY) : -1;
    });
  const snippetBefore = await docY();
  await page.locator("#ex-rack-row-3").getByRole("button", { name: "Remove" }).click();
  await expect(page.locator("#ex-rack-row-3")).toHaveCount(0);
  await expect(page.locator("#ex-rack-row-4").getByRole("button", { name: "Edit" })).toBeEnabled();
  await expect(page.locator("#ex-rack-row-4").getByRole("button", { name: "Remove" })).toBeEnabled();
  await page.locator("#ex-rack-row-4").getByRole("button", { name: "Remove" }).click();
  await expect(page.locator("#ex-rack-row-4")).toHaveCount(0);
  expect(await docY()).toBe(snippetBefore);
  await page.getByRole("button", { name: "Restore All Rows" }).click();
  await expect(page.locator("#ex-rack-row-3")).toBeVisible();
  await expect(page.locator("#ex-rack-row-4")).toBeVisible();
  expect(await docY()).toBe(snippetBefore);

  guard.assertClean();
});

test("live handle & password signup validates, computes strength, unlocks submit, and submits without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/signup-check");
  await guard.resetCls();

  const submitBtn = page.getByRole("button", { name: "Create Account" });
  await expect(submitBtn).toBeDisabled();

  const handleInput = page.getByPlaceholder("gopher_42");
  const emailInput = page.getByPlaceholder("you@company.dev");
  const passInput = page.getByPlaceholder("At least 8 chars, mixed case & symbol");

  await handleInput.fill("bluth");
  await expect(page.getByText("`bluth` is reserved")).toBeVisible();
  await emailInput.fill("bad-email");
  await expect(page.getByText("Enter a valid email address")).toBeVisible();
  await expect(submitBtn).toBeDisabled();

  await handleInput.fill("rustacean");
  await emailInput.fill("dev@bluth.rs");
  await expect(page.getByText("`bluth` is reserved")).toBeHidden();
  await expect(page.getByText("Enter a valid email address")).toBeHidden();

  await passInput.fill("Bluth2026!");
  await expect(page.getByText("strength 100%")).toBeVisible();
  await expect(submitBtn).toBeEnabled();

  await submitBtn.click();
  await expect(page.getByText("Reserved @rustacean for dev@bluth.rs — welcome aboard.")).toBeVisible();

  await guard.assertZeroCls("signup validation and submission");
  guard.assertClean();
});

test("deployment activity feed loads via click and intersection without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/activity-feed");
  await guard.resetCls();

  await expect(page.locator("#ex-feed-list li")).toHaveCount(5);

  // Toggle auto-load off and click Load Batch -> loading indicator clears cleanly
  await page.getByLabel("Auto-load sentinel via data-on-intersect").uncheck();
  await page.getByRole("button", { name: /Load Batch 2/ }).click();
  await expect(page.locator("#ex-feed-list li")).toHaveCount(10);
  await expect(page.getByText("Fetching batch…")).toBeHidden();
  await expect(page.getByRole("button", { name: /Load Batch 3/ })).toHaveAttribute(
    "aria-disabled",
    "false",
  );

  // Re-enable auto-load and scroll to trigger data-on-intersect
  await page.getByLabel("Auto-load sentinel via data-on-intersect").check();
  await page.locator("#ex-feed-footer").scrollIntoViewIfNeeded();
  await expect(page.locator("#ex-feed-list li")).toHaveCount(15);

  await guard.assertZeroCls("activity feed interactions");
  guard.assertClean();
});

test("crate inspector tabs load via data-init, switch panels, and lazy-load release notes without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/lazy-tabs");

  await expect(page.locator("#ex-crate-tab-panel")).toContainText("Overview");
  await expect(page.getByText("active tab #1")).toBeVisible();
  await guard.resetCls();

  await page.getByRole("tab", { name: "Benchmarks" }).click();
  await expect(page.locator("#ex-crate-tab-panel")).toContainText("Benchmarks");
  await expect(page.getByRole("tab", { name: "Benchmarks" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await expect(page.getByText("active tab #3")).toBeVisible();

  await page.locator("#ex-release-notes").scrollIntoViewIfNeeded();
  await expect(page.locator("#ex-release-notes")).toContainText(
    "v0.5.0 Release Notes (loaded on scroll)",
  );

  await guard.assertZeroCls("lazy tab switching and release notes");
  guard.assertClean();
});

test("streaming cargo pipeline streams progress, stages, and title updates without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/build-pipeline");
  await guard.resetCls();

  const runBtn = page.getByRole("button", { name: "Run Release Build" });
  await runBtn.click();

  await expect(page.getByText("Release build succeeded (100%).")).toBeVisible({
    timeout: 10_000,
  });
  await expect(page.locator("#ex-stage-0")).toContainText("done");
  await expect(page.locator("#ex-stage-3")).toContainText("done");
  await expect(runBtn).toBeEnabled();

  await guard.assertZeroCls("streaming build pipeline");
  guard.assertClean();
});

test("cluster telemetry morphs SVG shapes and toggles auto-poll without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/svg-gauge");
  await guard.resetCls();

  await expect(page.locator("#ex-telemetry-svg circle")).toHaveCount(3);
  await page.getByRole("button", { name: "Morph SVG Sample" }).click();
  await expect(page.locator("#ex-telemetry-svg rect")).toHaveCount(1);
  await expect(page.getByText(/Sample #2/)).toBeVisible();

  await page.getByRole("button", { name: "Morph SVG Sample" }).click();
  await expect(page.locator("#ex-telemetry-svg polygon")).toHaveCount(1);
  await expect(page.getByText(/Sample #3/)).toBeVisible();

  await page.getByLabel("Auto-poll every 2s").check();
  await expect(page.getByText("Live polling every 2s")).toBeVisible();
  await expect(page.getByText(/Sample #4/)).toBeVisible({ timeout: 5_000 });
  await page.getByLabel("Auto-poll every 2s").uncheck();

  await guard.assertZeroCls("SVG morphing and live polling");
  guard.assertClean();
});

test("plan configurator audits filtered patches, computes effect, and snapshots @peek without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/signal-audit");
  await expect(page.getByText("PRO × 5 seats = $95/mo")).toBeVisible();
  await guard.resetCls();

  await page.getByLabel("Plan Tier (watched)").selectOption("enterprise");
  await expect(page.getByText("ENTERPRISE × 5 seats = $245/mo")).toBeVisible();
  await expect(page.getByText(/Patch #1:/)).toBeVisible();

  await page.getByLabel("Seats (watched)").fill("10");
  await expect(page.getByText("ENTERPRISE × 10 seats = $490/mo")).toBeVisible();
  await expect(page.getByText(/Patch #2:/)).toBeVisible();

  // Editing excluded Notes must update JSON inspector WITHOUT incrementing Patch #2
  await page.getByLabel("Notes (excluded by filter)").fill("Silent note");
  await expect(page.locator("pre[data-json-signals__terse]")).toContainText("Silent note");
  await page.waitForTimeout(250);
  await expect(page.getByText(/Patch #2:/)).toBeVisible();

  // @peek still shows old seats until Refresh button clicked
  await expect(page.getByText("Snapshot #1 (@peek seats=5)")).toBeVisible();
  await page.getByRole("button", { name: "Refresh @peek Snapshot" }).click();
  await expect(page.getByText("Snapshot #2 (@peek seats=10)")).toBeVisible();

  await guard.assertZeroCls("plan configurator interactions");
  guard.assertClean();
});

test("command menu & event bus handles popover, bubbling, CustomEvent, fetch, throttle, and once without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/event-lab");
  await guard.resetCls();

  // Popover open + Escape dismiss + outside click dismiss
  await page.getByRole("button", { name: "Toggle Quick Menu" }).click();
  await expect(page.getByText("Command Menu Open")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByText("Command Menu Open")).toBeHidden();

  await page.getByRole("button", { name: "Toggle Quick Menu" }).click();
  await expect(page.getByText("Command Menu Open")).toBeVisible();
  await page.locator("h1").click();
  await expect(page.getByText("Command Menu Open")).toBeHidden();

  // Bubbling vs __stop
  await page.getByRole("button", { name: "Star (__stop)" }).click();
  await expect(page.getByText("Selected: None | Starred: true")).toBeVisible();
  await page.getByText("Release #42 (click card to select)").click();
  await expect(page.getByText("Selected: Release #42 | Starred: true")).toBeVisible();

  // CustomEvent + DatastarFetch
  await page.getByRole("button", { name: "Dispatch CustomEvent" }).click();
  await expect(page.getByText("Received: deploy.ready")).toBeVisible();
  await page.getByRole("button", { name: "Trigger SSE Fetch" }).click();
  await expect(page.getByText("Server SSE ping completed")).toBeVisible();
  await expect(page.getByText("Last datastar-fetch lifecycle: finished")).toBeVisible();

  // Throttle & Once
  await page.getByRole("button", { name: "Click Rapidly (400ms throttle)" }).click();
  await page.getByRole("button", { name: "Claim Once (__once)" }).click();
  await expect(
    page.getByText("Throttled hits: 1 | One-shot claimed: true"),
  ).toBeVisible();

  await guard.assertZeroCls("event lab interactions");
  guard.assertClean();
});

test("morph preservation & islands preserves details, client island, and binds on change without layout shift", async ({
  page,
}) => {
  const guard = await attachGuards(page);
  await page.goto("/examples/morph-islands");
  await guard.resetCls();

  // Close <details> (data-preserve-attr="open")
  const details = page.locator("#ex-island-shell details");
  await expect(details).toHaveAttribute("open", "");
  await details.locator("summary").click();
  await expect(details).not.toHaveAttribute("open", "");
  await guard.resetCls();

  // Write into uncontrolled scratchpad (data-ignore-morph)
  const scratchpad = page.getByPlaceholder("Uncontrolled local scratchpad…");
  await scratchpad.fill("my local draft");

  // Edit release tag using data-bind:island-tag__event.change
  const tagInput = page.getByLabel(/Release Tag/);
  await tagInput.fill("canary-v9");
  await tagInput.blur();
  await expect(page.locator("[data-ignore__self]")).toContainText("canary-v9");

  // Morph outer container via SSE
  await page.getByRole("button", { name: "Morph Outer Container via SSE" }).click();
  await expect(page.getByText("Server Morph Revision #2")).toBeVisible();
  await expect(page.getByText("Server saw tag `canary-v9`")).toBeVisible();

  // Preserved details stays closed & client island keeps local draft
  await expect(details).not.toHaveAttribute("open", "");
  await expect(scratchpad).toHaveValue("my local draft");

  await guard.assertZeroCls("morph preservation interactions");
  guard.assertClean();
});
