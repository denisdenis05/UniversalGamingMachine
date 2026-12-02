import { beforeEach, describe, expect, it, vi } from "vitest";
const bridge = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => bridge);
import { changeSettings, readSettings } from "../src/features/settings/api";
describe("settings native boundary", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });
  it("reports native services honestly in the browser", async () => {
    bridge.isTauri.mockReturnValue(false);
    const state = await readSettings();
    expect(state.wifi).toEqual([]);
    expect(state.wifi_error).toContain("native Linux");
    expect(state.bluetooth_error).toContain("native Linux");
    expect(bridge.invoke).not.toHaveBeenCalled();
    await expect(changeSettings({ kind: "scan" })).rejects.toThrow(
      "native Linux",
    );
  });
  it("sends predefined device actions to the native adapter", async () => {
    bridge.isTauri.mockReturnValue(true);
    bridge.invoke.mockResolvedValue(undefined);
    await changeSettings({
      kind: "bluetooth_connect",
      address: "AA:BB:CC:DD:EE:FF",
      pair: true,
    });
    expect(bridge.invoke).toHaveBeenCalledWith("settings_action", {
      action: {
        kind: "bluetooth_connect",
        address: "AA:BB:CC:DD:EE:FF",
        pair: true,
      },
    });
  });
  it("propagates service errors for controller-dismissible feedback", async () => {
    bridge.isTauri.mockReturnValue(true);
    bridge.invoke.mockRejectedValue(new Error("NetworkManager is unavailable"));
    await expect(
      changeSettings({ kind: "wifi_power", enabled: true }),
    ).rejects.toThrow("NetworkManager is unavailable");
  });
});
