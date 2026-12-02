import { invoke } from "@tauri-apps/api/core";
import { native } from "../../backend";
export interface LibraryEntry {
  id: string;
  title: string;
  source: "steam1" | "steam2" | "local";
  available: boolean;
  unavailable_reason: string | null;
  platform?: string | null;
  platform_label?: string | null;
  engine?: string | null;
  optical?: boolean;
  evidence?: string | null;
  experimental?: boolean;
}
export interface LibrarySnapshot {
  entries: LibraryEntry[];
  path: string;
  diagnostics?: string[];
  scanning?: boolean;
  emulator_configuration_path?: string;
}
export const libraryList = () =>
  native
    ? invoke<LibrarySnapshot>("library_list")
    : Promise.resolve<LibrarySnapshot>({
        entries: [],
        path: "~/.config/gaming-console/library.toml",
      });
export const libraryLaunch = (id: string) =>
  native
    ? invoke<void>("library_launch", { id })
    : Promise.reject(
        new Error("Launching is available in the native application."),
      );

export interface EmulatorPlatform {
  id: string;
  label: string;
  experimental: boolean;
}
export const emulatorPlatforms = () =>
  native
    ? invoke<EmulatorPlatform[]>("emulation_platforms")
    : Promise.resolve<EmulatorPlatform[]>([]);
export const identifyMedia = (id: string, platform: string | null) =>
  native
    ? invoke<void>("emulation_identify", { id, platform })
    : Promise.reject(
        new Error("Media identification requires the native application."),
      );
export const ejectMedia = (id: string) =>
  native
    ? invoke<void>("emulation_eject", { id })
    : Promise.reject(
        new Error("Disc control requires the native application."),
      );
export const refreshMedia = () =>
  native ? invoke<void>("emulation_refresh") : Promise.resolve();
