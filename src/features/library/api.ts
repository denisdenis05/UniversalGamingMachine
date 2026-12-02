import { invoke } from "@tauri-apps/api/core";
import { native } from "../../backend";
export interface LibraryEntry {
  id: string;
  title: string;
  source: "steam1" | "steam2" | "local";
  available: boolean;
  unavailable_reason: string | null;
}
export interface LibrarySnapshot {
  entries: LibraryEntry[];
  path: string;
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
