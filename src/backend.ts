import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
export interface Configuration {
  names: [string, string];
  path: string;
  version: string;
  sway: boolean;
}
export interface ControllerStatus {
  names: string[];
  error: string | null;
}
export const native = isTauri();
export const defaults: Configuration = {
  names: ["1", "2"],
  path: "~/.config/gaming-console/config.toml",
  version: "0.1.0",
  sway: false,
};
export const configuration = () =>
  native ? invoke<Configuration>("configuration") : Promise.resolve(defaults);
export const controllerStatus = () =>
  native
    ? invoke<ControllerStatus>("controller_status")
    : Promise.resolve({ names: [], error: null });
export const launch = (index: number) =>
  native
    ? invoke<string>("launch", { index })
    : Promise.reject(
        new Error(
          "Launching is available in the native application. Run npm run tauri dev.",
        ),
      );
export async function subscribe<T>(name: string, handler: (value: T) => void) {
  return native ? listen<T>(name, (event) => handler(event.payload)) : () => {};
}

export const frontendReady = () =>
  native ? invoke<void>("frontend_ready") : Promise.resolve();
