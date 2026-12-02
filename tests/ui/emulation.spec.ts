import { test, expect, type Page } from "@playwright/test";

const LIBRARY_TAB_NAME = "Library";
const SYNTHETIC_MEDIA_TITLE = "Synthetic media";
const PHYSICAL_DISC_TITLE = "Physical test disc";
const IDENTIFIED_PLATFORM = "ps2";
const NEXT_PLATFORM_IDENTIFIER = "ps3";
const CONTROLLER_RELEASE_MILLISECONDS = 45;

async function installBridge(page: Page) {
  await page.addInitScript(() => {
    const browser = window as any;
    browser.isTauri = true;
    browser.operations = [];
    browser.assignedPlatform = null;
    browser.includeDisc = true;
    let nextIdentifier = 1;
    const callbacks = new Map<number, Function>();
    const listeners = new Map<string, number[]>();
    browser.controllerFrame = (buttons: string[]) => {
      for (const identifier of listeners.get("controller-frame") ?? [])
        callbacks.get(identifier)?.({ payload: { buttons, x: 0, y: 0 } });
    };
    browser.libraryChanged = () => {
      for (const identifier of listeners.get("library-changed") ?? [])
        callbacks.get(identifier)?.({ payload: null });
    };
    browser.__TAURI_INTERNALS__ = {
      transformCallback: (callback: Function) => {
        const identifier = nextIdentifier++;
        callbacks.set(identifier, callback);
        return identifier;
      },
      unregisterCallback: (identifier: number) => callbacks.delete(identifier),
      invoke: async (command: string, commandArguments: any) => {
        if (command === "plugin:event|listen") {
          listeners.set(commandArguments.event, [
            ...(listeners.get(commandArguments.event) ?? []),
            commandArguments.handler,
          ]);
          return nextIdentifier++;
        }
        if (command === "configuration")
          return {
            names: ["Denis", "Ale"],
            path: "/test/config.toml",
            version: "0.1.0",
            sway: true,
          };
        if (command === "controller_status")
          return { names: ["Test controller"], error: null };
        if (command === "emulation_platforms")
          return Array.from({ length: 8 }, (_, position) => ({
            id:
              position === 0
                ? "ps2"
                : position === 6
                  ? "ps3"
                  : `platform-${position}`,
            label:
              position === 0
                ? "PlayStation 2"
                : position === 6
                  ? "PlayStation 3"
                  : `Platform ${position}`,
            experimental: false,
          }));
        if (command === "library_list")
          return {
            path: "/test/library.toml",
            diagnostics: [],
            scanning: false,
            entries: [
              {
                id: "media-fixture",
                title: "Synthetic media",
                source: "local",
                platform: browser.assignedPlatform,
                platform_label: browser.assignedPlatform
                  ? "PlayStation 2"
                  : "Unidentified media",
                engine: browser.assignedPlatform ? "pcsx2-qt" : null,
                available: !!browser.assignedPlatform,
                unavailable_reason: browser.assignedPlatform
                  ? null
                  : "Needs identification",
                optical: false,
              },
              ...(browser.includeDisc
                ? [
                    {
                      id: "media-disc",
                      title: "Physical test disc",
                      source: "local",
                      platform: "ps2",
                      platform_label: "PlayStation 2",
                      engine: "pcsx2-qt",
                      available: true,
                      unavailable_reason: null,
                      optical: true,
                    },
                  ]
                : []),
            ],
          };
        if (command === "emulation_identify") {
          browser.assignedPlatform = commandArguments.platform;
          browser.operations.push({ command, commandArguments });
          return null;
        }
        if (command === "emulation_eject") {
          browser.includeDisc = false;
          browser.operations.push({ command, commandArguments });
          return null;
        }
        if (command === "library_launch") {
          browser.operations.push({ command, commandArguments });
          return null;
        }
        if (command === "emulation_refresh") {
          setTimeout(browser.libraryChanged, 0);
          return null;
        }
        return null;
      },
    };
  });
}
async function controllerPress(page: Page, action: string) {
  await page.evaluate(() => (window as any).controllerFrame([]));
  await page.waitForTimeout(CONTROLLER_RELEASE_MILLISECONDS);
  await page.evaluate(
    (action) => (window as any).controllerFrame([action]),
    action,
  );
  await page.waitForTimeout(CONTROLLER_RELEASE_MILLISECONDS);
  await page.evaluate(() => (window as any).controllerFrame([]));
  await page.waitForTimeout(CONTROLLER_RELEASE_MILLISECONDS);
}

test("unknown media is identified with a controller and launches by trusted ID", async ({
  page,
}) => {
  await installBridge(page);
  await page.goto("/");
  await controllerPress(page, "next");
  await controllerPress(page, "next");
  const entry = page.getByRole("button", {
    name: new RegExp(SYNTHETIC_MEDIA_TITLE),
  });
  await expect(entry).toContainText("Needs identification");
  await controllerPress(page, "confirm");
  const dialog = page.getByRole("dialog");
  await expect(dialog).toContainText("CHOOSE PLATFORM");
  await expect(
    page.locator("[data-focus-key=media-options-back]"),
  ).toBeFocused();
  await controllerPress(page, "next");
  await expect(
    page.getByRole("tab", { name: LIBRARY_TAB_NAME }),
  ).toHaveAttribute("aria-selected", "true");
  await page
    .locator("[data-focus-key=media-platform-ps2]")
    .evaluate((element: HTMLElement) => element.focus());
  await controllerPress(page, "confirm");
  await expect(dialog).not.toBeVisible();
  await expect(entry).toContainText("pcsx2-qt");
  await expect(entry).toBeFocused();
  await controllerPress(page, "confirm");
  expect(await page.evaluate(() => (window as any).operations)).toEqual([
    {
      command: "emulation_identify",
      commandArguments: { id: "media-fixture", platform: IDENTIFIED_PLATFORM },
    },
    { command: "library_launch", commandArguments: { id: "media-fixture" } },
  ]);
});

test("platform pages and disc eject remain inside media dialog", async ({
  page,
}) => {
  await installBridge(page);
  await page.goto("/");
  await page.getByRole("tab", { name: LIBRARY_TAB_NAME }).click();
  await page
    .getByRole("button", { name: new RegExp(SYNTHETIC_MEDIA_TITLE) })
    .click();
  await page.getByRole("button", { name: "Next platforms" }).click();
  await expect(
    page.locator(`[data-focus-key=media-platform-${NEXT_PLATFORM_IDENTIFIER}]`),
  ).toBeVisible();
  await controllerPress(page, "cancel");
  await expect(page.getByRole("dialog")).not.toBeVisible();
  await page
    .getByRole("button", { name: new RegExp(PHYSICAL_DISC_TITLE) })
    .hover();
  await controllerPress(page, "options");
  await expect(page.getByRole("dialog")).toContainText("MEDIA OPTIONS");
  await expect(
    page.getByRole("button", { name: "Choose platform", exact: true }),
  ).not.toBeVisible();
  await page.getByRole("button", { name: "Eject disc", exact: true }).click();
  await expect(
    page.getByRole("button", { name: new RegExp(PHYSICAL_DISC_TITLE) }),
  ).not.toBeVisible();
  expect(await page.evaluate(() => (window as any).operations)).toContainEqual({
    command: "emulation_eject",
    commandArguments: { id: "media-disc" },
  });
});

test("media chooser stays within television viewports", async ({ page }) => {
  await installBridge(page);
  for (const viewport of [
    { width: 1920, height: 1080 },
    { width: 3840, height: 2160 },
  ]) {
    await page.setViewportSize(viewport);
    await page.goto("/");
    await page.getByRole("tab", { name: LIBRARY_TAB_NAME }).click();
    await page
      .getByRole("button", { name: new RegExp(SYNTHETIC_MEDIA_TITLE) })
      .click();
    const dialog = page.getByRole("dialog");
    await expect(dialog).toBeVisible();
    const bounds = await dialog.boundingBox();
    expect(bounds).not.toBeNull();
    expect(bounds!.y).toBeGreaterThanOrEqual(0);
    expect(bounds!.y + bounds!.height).toBeLessThanOrEqual(viewport.height);
    await page.screenshot({
      path: `artifacts/library-media-${viewport.height}p.png`,
    });
  }
});
