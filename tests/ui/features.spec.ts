import { test, expect, type Page } from "@playwright/test";
async function mockNative(page: Page) {
  await page.addInitScript(() => {
    const w = window as any;
    w.isTauri = true;
    w.operations = [];
    w.receiverRunning = false;
    let next = 1;
    const callbacks = new Map<number, Function>();
    const listeners = new Map<string, number[]>();
    w.frame = (buttons: string[]) => {
      for (const id of listeners.get("controller-frame") ?? [])
        callbacks.get(id)?.({ payload: { buttons, x: 0, y: 0 } });
    };
    w.__TAURI_INTERNALS__ = {
      transformCallback: (callback: Function) => {
        const id = next++;
        callbacks.set(id, callback);
        return id;
      },
      unregisterCallback: (id: number) => callbacks.delete(id),
      invoke: async (command: string, args: any) => {
        if (command === "plugin:event|listen") {
          listeners.set(args.event, [
            ...(listeners.get(args.event) ?? []),
            args.handler,
          ]);
          return next++;
        }
        if (command === "configuration")
          return {
            names: ["Denis", "Ale"],
            path: "/test/config.toml",
            version: "0.1.0",
            sway: true,
          };
        if (command === "receiver_status")
          return {
            running: w.receiverRunning,
            destination: "/home/player/Games/Incoming",
            alias: "Gaming Console",
          };
        if (command === "receiver_set_enabled") {
          w.receiverRunning = args.enabled;
          w.operations.push({ command, args });
          return null;
        }
        if (command === "suspend_machine" || command === "reboot_machine") {
          if (w.powerError) throw new Error(w.powerError);
          w.operations.push({ command, args });
          if (w.holdPowerAction)
            await new Promise<void>((resolve) => {
              w.completePowerAction = resolve;
            });
          return null;
        }
        if (command === "controller_status")
          return { names: ["Test controller"], error: null };
        if (command === "library_list")
          return {
            path: "/test/library.toml",
            entries: Array.from({ length: 7 }, (_, i) => ({
              id: `fixture-${i}`,
              title: `Fixture ${i + 1}`,
              source: i === 0 ? "steam2" : "local",
              available: true,
              unavailable_reason: null,
            })),
          };
        if (command === "settings_snapshot")
          return {
            wifi_enabled: true,
            wifi_error: null,
            wifi: [
              {
                ssid: "Test network",
                bssid: "AA:BB:CC:DD:EE:FF",
                interface: "wlan0",
                signal: 80,
                security: "WPA2",
                connected: false,
              },
            ],
            bluetooth_enabled: true,
            bluetooth_error: null,
            bluetooth: [
              {
                address: "11:22:33:44:55:66",
                name: "Test DualSense",
                paired: false,
                connected: false,
              },
            ],
          };
        if (
          ["force_close_steam", "library_launch", "settings_action"].includes(
            command,
          )
        ) {
          w.operations.push({ command, args });
          return null;
        }
        return null;
      },
    };
  });
}
async function press(page: Page, action: string) {
  await page.evaluate(() => (window as any).frame([]));
  await page.waitForTimeout(40);
  await page.evaluate((a) => (window as any).frame([a]), action);
  await page.waitForTimeout(45);
  await page.evaluate(() => (window as any).frame([]));
  await page.waitForTimeout(40);
}
test("curated Library pagination and native entry IDs", async ({ page }) => {
  await mockNative(page);
  await page.goto("/");
  await press(page, "next");
  await press(page, "next");
  await expect(
    page.getByRole("heading", { name: "Library", exact: true }),
  ).toBeVisible();
  await expect(page.locator(".library-game")).toHaveCount(6);
  await expect(page.locator(".library-game").first()).toContainText(
    "Steam Ale",
  );
  await expect(
    page.locator("[data-focus-key=library-fixture-0]"),
  ).toBeFocused();
  await press(page, "confirm");
  expect(await page.evaluate(() => (window as any).operations)).toContainEqual({
    command: "library_launch",
    args: { id: "fixture-0" },
  });
  await page.getByRole("button", { name: "Next", exact: true }).click();
  await expect(page.locator(".library-game")).toHaveCount(1);
  await expect(
    page.locator("[data-focus-key=library-fixture-6]"),
  ).toBeFocused();
});
test("Wi-Fi password keyboard traps controller tabs and submits typed actions", async ({
  page,
}) => {
  await mockNative(page);
  await page.goto("/");
  await press(page, "previous");
  await page.getByRole("button", { name: /Test network/ }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await expect(page.locator("[data-focus-key=password-key-0]")).toBeFocused();
  await press(page, "confirm");
  await expect(page.getByLabel("Password, 1 characters")).toBeVisible();
  await press(page, "next");
  await expect(
    page.getByRole("tab", { name: "Settings", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  await page.getByRole("button", { name: "Connect", exact: true }).click();
  await expect(page.getByRole("dialog")).not.toBeVisible();
  expect(await page.evaluate(() => (window as any).operations)).toContainEqual({
    command: "settings_action",
    args: {
      action: {
        kind: "wifi_connect",
        bssid: "AA:BB:CC:DD:EE:FF",
        interface: "wlan0",
        password: "1",
      },
    },
  });
  await page.getByRole("button", { name: "Bluetooth", exact: true }).click();
  await page.getByRole("button", { name: /Test DualSense/ }).click();
  expect(await page.evaluate(() => (window as any).operations)).toContainEqual({
    command: "settings_action",
    args: {
      action: {
        kind: "bluetooth_connect",
        address: "11:22:33:44:55:66",
        pair: true,
      },
    },
  });
});

test("Options popup closes only the selected environment and blocks tab changes", async ({
  page,
}) => {
  await mockNative(page);
  await page.goto("/");
  await press(page, "next");
  await press(page, "options");
  const dialog = page.getByRole("dialog");
  await expect(dialog).toBeVisible();
  await expect(
    dialog.getByRole("heading", { name: "Steam Ale", exact: true }),
  ).toBeVisible();
  await expect(
    page.locator("[data-focus-key=steam-options-back]"),
  ).toBeFocused();
  await press(page, "next");
  await expect(
    page.getByRole("tab", { name: "Steam Ale", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  await press(page, "cancel");
  await expect(dialog).not.toBeVisible();
  await page.keyboard.press("F10");
  await expect(dialog).toBeVisible();
  await press(page, "up");
  await expect(
    page.getByRole("button", { name: "Restart system" }),
  ).toBeFocused();
  await press(page, "up");
  await expect(
    page.locator("[data-focus-key=steam-options-sleep]"),
  ).toBeFocused();
  await press(page, "up");
  await expect(
    page.locator("[data-focus-key=steam-options-force]"),
  ).toBeFocused();
  await press(page, "confirm");
  await expect(dialog).not.toBeVisible();
  expect(await page.evaluate(() => (window as any).operations)).toEqual([
    { command: "force_close_steam", args: { index: 1 } },
  ]);
  await press(page, "next");
  await press(page, "options");
  await expect(page.getByRole("dialog")).not.toBeVisible();
});

test("Library background options receive games and stop the machine while selected games keep their own menu", async ({
  page,
}) => {
  await mockNative(page);
  await page.goto("/");
  await press(page, "next");
  await press(page, "next");
  await expect(
    page.locator("[data-focus-key=library-fixture-0]"),
  ).toBeFocused();
  await press(page, "options");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await press(page, "cancel");
  await press(page, "options");
  await expect(
    page.getByRole("dialog", { name: "Library options" }),
  ).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Back", exact: true }),
  ).toBeFocused();
  await press(page, "next");
  await expect(
    page.getByRole("tab", { name: "Library", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  await page.getByRole("button", { name: /Receive games/ }).click();
  await expect(
    page.getByRole("button", { name: "Back", exact: true }),
  ).toBeFocused();
  await page.getByRole("button", { name: "Start receiving" }).click();
  await expect(
    page.getByRole("button", { name: "Stop receiving" }),
  ).toBeVisible();
  await press(page, "cancel");
  await press(page, "options");
  await page.getByRole("button", { name: /Receive games/ }).click();
  await page.getByRole("button", { name: "Stop receiving" }).click();
  await expect(
    page.getByRole("button", { name: "Start receiving" }),
  ).toBeVisible();
  await press(page, "cancel");
  await press(page, "options");
  await page.getByRole("button", { name: "Stop machine" }).click();
  expect(await page.evaluate(() => (window as any).operations)).toEqual(
    expect.arrayContaining([
      { command: "receiver_set_enabled", args: { enabled: true } },
      { command: "receiver_set_enabled", args: { enabled: false } },
      { command: "suspend_machine", args: {} },
    ]),
  );
});
test("Stop machine is present on both Steam menus and directly in Settings", async ({
  page,
}) => {
  await mockNative(page);
  await page.goto("/");
  for (const tabName of ["Steam Denis", "Steam Ale"]) {
    await expect(
      page.getByRole("tab", { name: tabName, exact: true }),
    ).toHaveAttribute("aria-selected", "true");
    await press(page, "options");
    await expect(
      page.getByRole("button", { name: "Stop machine" }),
    ).toBeVisible();
    await press(page, "cancel");
    await press(page, "next");
  }
  await press(page, "next");
  await expect(
    page.getByRole("button", { name: "Stop machine" }),
  ).toBeVisible();
  await press(page, "options");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.getByRole("button", { name: "Stop machine" }).click();
  expect(await page.evaluate(() => (window as any).operations)).toContainEqual({
    command: "suspend_machine",
    args: {},
  });
});

test("LocalSend controls remain visible at television resolutions", async ({
  page,
}) => {
  await mockNative(page);
  for (const viewport of [
    { width: 1920, height: 1080 },
    { width: 3840, height: 2160 },
  ]) {
    await page.setViewportSize(viewport);
    await page.goto("/");
    await expect(page.locator("[data-focus-key=launch]")).toBeFocused();
    await page.getByRole("tab", { name: "Library", exact: true }).click();
    await expect(
      page.getByRole("heading", { name: "Library", exact: true }),
    ).toBeVisible();
    await page.keyboard.press("Escape");
    await page.keyboard.press("F10");
    await page.getByRole("button", { name: /Receive games/ }).click();
    const dialog = page.getByRole("dialog", {
      name: "Receive games with LocalSend",
    });
    await expect(dialog).toBeVisible();
    const bounds = await dialog.boundingBox();
    expect(bounds).not.toBeNull();
    expect(bounds!.y).toBeGreaterThanOrEqual(0);
    expect(bounds!.y + bounds!.height).toBeLessThanOrEqual(viewport.height);
    await expect(
      page.getByRole("button", { name: "Back", exact: true }),
    ).toBeInViewport();
  }
});

test("Restart system uses reboot from both Steam menus, Library and Settings", async ({
  page,
}) => {
  await mockNative(page);
  await page.goto("/");
  for (const tabName of ["Steam Denis", "Steam Ale", "Library"]) {
    await page.getByRole("tab", { name: tabName, exact: true }).click();
    if (tabName === "Library") await press(page, "cancel");
    await press(page, "options");
    await expect(page.getByRole("button", { name: /Back$/ })).toBeFocused();
    await press(page, "up");
    await expect(
      page.getByRole("button", { name: "Restart system" }),
    ).toBeFocused();
    await press(page, "confirm");
    await press(page, "cancel");
  }
  await page.getByRole("tab", { name: "Settings", exact: true }).click();
  await page.getByRole("button", { name: "Restart system" }).click();
  expect(await page.evaluate(() => (window as any).operations)).toEqual(
    Array.from({ length: 4 }, () => ({ command: "reboot_machine", args: {} })),
  );
});

test("Restart denial is displayed and does not request sleep", async ({
  page,
}) => {
  await mockNative(page);
  await page.goto("/");
  await page.evaluate(() => {
    (window as any).powerError =
      "Reboot unavailable without additional authorization";
  });
  await press(page, "options");
  await page.getByRole("button", { name: "Restart system" }).click();
  await expect(
    page.getByText("Reboot unavailable without additional authorization", {
      exact: true,
    }),
  ).toBeVisible();
  expect(await page.evaluate(() => (window as any).operations)).toEqual([]);
});

test("A pending restart ignores repeated controller activation", async ({
  page,
}) => {
  await mockNative(page);
  await page.goto("/");
  await page.evaluate(() => {
    (window as any).holdPowerAction = true;
  });
  await press(page, "options");
  await press(page, "up");
  await press(page, "confirm");
  await expect(
    page.getByRole("button", { name: "Restarting…" }),
  ).toHaveAttribute("aria-disabled", "true");
  await press(page, "confirm");
  expect(await page.evaluate(() => (window as any).operations)).toEqual([
    { command: "reboot_machine", args: {} },
  ]);
  await page.evaluate(() => (window as any).completePowerAction());
  await expect(
    page.getByRole("button", { name: "Restart system" }),
  ).toHaveAttribute("aria-disabled", "false");
});
