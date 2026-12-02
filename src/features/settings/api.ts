import { invoke, isTauri } from "@tauri-apps/api/core";
export interface WifiNetwork {
  ssid: string;
  bssid: string;
  interface: string;
  signal: number;
  security: string;
  connected: boolean;
}
export interface BluetoothDevice {
  address: string;
  name: string;
  paired: boolean;
  connected: boolean;
}
export interface SettingsSnapshot {
  wifi: WifiNetwork[];
  wifi_enabled: boolean;
  wifi_error: string | null;
  bluetooth: BluetoothDevice[];
  bluetooth_enabled: boolean;
  bluetooth_error: string | null;
}
export type SettingsAction =
  | { kind: "scan" }
  | { kind: "wifi_power" | "bluetooth_power"; enabled: boolean }
  | { kind: "wifi_connect"; bssid: string; interface: string; password: string }
  | { kind: "wifi_disconnect"; interface: string }
  | { kind: "bluetooth_connect"; address: string; pair: boolean }
  | { kind: "bluetooth_disconnect"; address: string };
export function readSettings(): Promise<SettingsSnapshot> {
  if (!isTauri())
    return Promise.resolve({
      wifi: [],
      bluetooth: [],
      wifi_enabled: false,
      bluetooth_enabled: false,
      wifi_error: "Wi-Fi is available in the native Linux application.",
      bluetooth_error:
        "Bluetooth is available in the native Linux application.",
    });
  return invoke("settings_snapshot");
}
export function changeSettings(action: SettingsAction): Promise<void> {
  if (!isTauri())
    return Promise.reject(
      new Error("Connections are available in the native Linux application."),
    );
  return invoke("settings_action", { action });
}
