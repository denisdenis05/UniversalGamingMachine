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
    browser.mediaJob = null;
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
        if (command === "emulation_readiness")
          return Array.from({ length: 5 }, (_, position) => ({
            platform: `fixture-${position}`,
            label: `Emulator ${position}`,
            program: "fixture-backend",
            enabled: true,
            executable: position === 0,
            missing_requirements: [],
            version: position === 0 ? "Fixture version" : null,
            version_error: null,
            experimental: false,
          }));
        if (command === "emulation_job_status") return browser.mediaJob;
        if (command === "emulation_verify" || command === "emulation_import") {
          browser.operations.push({ command, commandArguments });
          browser.mediaJob = {
            entry: commandArguments.id,
            operation:
              command === "emulation_verify" ? "verification" : "disc import",
            phase: "running",
            completed_bytes: 1048576,
            total_bytes: 2097152,
            message: "Reading fixture…",
          };
          return null;
        }
        if (command === "emulation_job_cancel") {
          browser.operations.push({ command });
          browser.mediaJob = {
            ...browser.mediaJob,
            phase: "cancelled",
            message: "Operation cancelled",
          };
          return null;
        }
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

test("media verification exposes progress, contains controller input and cancels once", async ({
  page,
}) => {
  await installBridge(page);
  await page.goto("/");
  await page.getByRole("tab", { name: LIBRARY_TAB_NAME }).click();
  await page.evaluate(() => {
    (window as any).assignedPlatform = "ps2";
    (window as any).libraryChanged();
  });
  const entry = page.getByRole("button", {
    name: new RegExp(SYNTHETIC_MEDIA_TITLE),
  });
  await expect(entry).toContainText("pcsx2-qt");
  await entry.hover();
  await controllerPress(page, "options");
  await page
    .getByRole("button", { name: "Verify media / find identical copies" })
    .hover();
  await controllerPress(page, "confirm");
  const dialog = page.getByRole("dialog");
  await expect(dialog).toContainText("verification");
  await expect(page.getByRole("progressbar")).toHaveAttribute("value", "50");
  await controllerPress(page, "next");
  await expect(
    page.getByRole("tab", { name: LIBRARY_TAB_NAME }),
  ).toHaveAttribute("aria-selected", "true");
  await page.getByRole("button", { name: "Cancel operation" }).hover();
  await controllerPress(page, "confirm");
  await expect(dialog).toContainText("Operation cancelled");
  await controllerPress(page, "cancel");
  await expect(dialog).not.toBeVisible();
  expect(await page.evaluate(() => (window as any).operations)).toEqual([
    { command: "emulation_verify", commandArguments: { id: "media-fixture" } },
    { command: "emulation_job_cancel" },
  ]);
});

test("disc import runs in the background and can be reopened after navigating tabs", async ({
  page,
}) => {
  await installBridge(page);
  await page.goto("/");
  await page.getByRole("tab", { name: LIBRARY_TAB_NAME }).click();
  await page
    .getByRole("button", { name: new RegExp(PHYSICAL_DISC_TITLE) })
    .hover();
  await controllerPress(page, "options");
  await page.getByRole("button", { name: "Import disc to storage" }).click();
  await expect(page.getByRole("dialog")).toContainText("disc import");
  await controllerPress(page, "cancel");
  await expect(page.getByRole("dialog")).not.toBeVisible();
  await controllerPress(page, "next");
  await expect(page.getByRole("tab", { name: "Settings" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await controllerPress(page, "previous");
  await expect(
    page.getByRole("button", { name: /disc import.*View progress/ }),
  ).toBeVisible();
  await page
    .getByRole("button", { name: /disc import.*View progress/ })
    .click();
  await expect(page.getByRole("dialog")).toContainText("Reading fixture");
  expect(await page.evaluate(() => (window as any).operations)).toEqual([
    { command: "emulation_import", commandArguments: { id: "media-disc" } },
  ]);
});

test("Settings exposes backend availability and controller pagination", async ({
  page,
}) => {
  await installBridge(page);
  await page.goto("/");
  await page.getByRole("tab", { name: "Settings" }).click();
  await page.getByRole("button", { name: "Emulators", exact: true }).hover();
  await controllerPress(page, "confirm");
  await page.getByRole("button", { name: "Check backends" }).hover();
  await controllerPress(page, "confirm");
  await expect(page.getByLabel("Emulator readiness")).toContainText(
    "Backend found",
  );
  await expect(page.getByLabel("Emulator readiness")).toContainText(
    "Install backend",
  );
  await page.getByRole("button", { name: "Next backends" }).hover();
  await controllerPress(page, "confirm");
  await expect(page.getByLabel("Emulator readiness")).toContainText(
    "Emulator 4",
  );
});
