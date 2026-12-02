import { test, expect } from "@playwright/test";
test("four tabs, wrap, curated library, launch failure and controller-only dismiss", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1920, height: 1080 });
  await page.goto("/");
  await expect(page.getByRole("tab")).toHaveText([
    "Steam 1",
    "Steam 2",
    "Library",
    "Settings",
  ]);
  await expect(page.locator('[data-focus-key="launch"]')).toBeFocused();
  await page.keyboard.press("q");
  await expect(page.getByRole("tab", { name: "Settings" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await page.keyboard.press("e");
  await expect(
    page.getByRole("tab", { name: "Steam 1", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  await expect(page.locator('[data-focus-key="launch"]')).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("alertdialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("alertdialog")).not.toBeVisible();
  await page.keyboard.press("e");
  await page.keyboard.press("e");
  await expect(
    page.getByRole("heading", { name: "Library", exact: true }),
  ).toBeVisible();
  await expect(page.locator("main img")).toHaveCount(0);
  await page.keyboard.press("e");
  await page.getByRole("button", { name: "About", exact: true }).click();
  await expect(page.getByText("Waiting for a controller")).toBeVisible();
});
test("1080p and 4K screenshots and bounded layouts", async ({ page }) => {
  for (const [width, height] of [
    [1920, 1080],
    [3840, 2160],
  ]) {
    await page.setViewportSize({ width, height });
    await page.goto("/");
    await expect(page.locator('[data-focus-key="launch"]')).toBeFocused();
    await expect(page.locator(".screen")).toHaveCSS("opacity", "1");
    await expect(page.locator('[data-focus-key="launch"]')).toHaveClass(
      /is-focused/,
    );
    await page.screenshot({
      path: `artifacts/steam-${height}p.png`,
      animations: "disabled",
    });
    expect(
      await page.evaluate(
        () =>
          document.documentElement.scrollWidth <= innerWidth &&
          document.documentElement.scrollHeight <= innerHeight,
      ),
    ).toBe(true);
    await page.keyboard.press("e");
    await page.keyboard.press("e");
    await page.keyboard.press("e");
    await expect(
      page.getByRole("heading", { name: "Settings", exact: true }),
    ).toBeVisible();
    await expect(page.locator(".screen")).toHaveCSS("opacity", "1");
    await page.screenshot({
      path: `artifacts/settings-${height}p.png`,
      animations: "disabled",
    });
  }
});
test("browser standard gamepad follows edges, repeats and focus gating", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const pad = {
      id: "Simulated standard controller",
      index: 0,
      connected: true,
      mapping: "standard",
      axes: [0, 0],
      buttons: Array.from({ length: 17 }, () => ({
        pressed: false,
        value: 0,
        touched: false,
      })),
      timestamp: 0,
    };
    Object.defineProperty(navigator, "getGamepads", { value: () => [pad] });
    (window as any).testPad = pad;
  });
  await page.goto("/");
  await expect(page.locator('[data-focus-key="launch"]')).toBeFocused();
  await page.waitForTimeout(100);
  await page.evaluate(() => {
    (window as any).testPad.buttons[5].pressed = true;
  });
  await expect(
    page.getByRole("tab", { name: "Steam 2", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  await page.waitForTimeout(500);
  await expect(
    page.getByRole("tab", { name: "Steam 2", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  await page.evaluate(() => {
    (window as any).testPad.buttons[5].pressed = false;
  });
  await page.waitForTimeout(50);
  await page.evaluate(() => window.dispatchEvent(new Event("blur")));
  await page.evaluate(() => {
    (window as any).testPad.buttons[5].pressed = true;
  });
  await page.waitForTimeout(100);
  await expect(
    page.getByRole("tab", { name: "Steam 2", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await page.waitForTimeout(100);
  await expect(
    page.getByRole("tab", { name: "Steam 2", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  await page.evaluate(() => {
    (window as any).testPad.buttons[5].pressed = false;
  });
  await page.waitForTimeout(50);
  await page.evaluate(() => {
    (window as any).testPad.buttons[5].pressed = true;
  });
  await expect(
    page.getByRole("tab", { name: "Library", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
});
test("native bridge uses configured names and predefined launch indices", async ({
  page,
}) => {
  await page.addInitScript(() => {
    (window as any).isTauri = true;
    (window as any).launches = [];
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (command: string, args: any) => {
        if (command === "configuration")
          return {
            names: ["Denis", "Alex"],
            path: "/test/config.toml",
            version: "0.1.0",
            sway: true,
          };
        if (command === "controller_status")
          return { names: ["DualSense (simulated)"], error: null };
        if (command === "launch") {
          (window as any).launches.push(args.index);
          throw "Simulated native launch failure";
        }
        return 1;
      },
      transformCallback: () => 1,
      unregisterCallback: () => {},
    };
  });
  await page.goto("/");
  await expect(page.getByRole("tab")).toHaveText([
    "Steam Denis",
    "Steam Alex",
    "Library",
    "Settings",
  ]);
  await expect(page.locator('[data-focus-key="launch"]')).toBeFocused();
  await page.keyboard.press("e");
  await expect(
    page.getByRole("button", { name: "Press X to open Steam Alex" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("alertdialog")).toBeVisible();
  expect(await page.evaluate(() => (window as any).launches)).toEqual([1]);
  await page.keyboard.press("ArrowUp");
  await expect(page.locator('[data-focus-key="dismiss"]')).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("alertdialog")).not.toBeVisible();
});
