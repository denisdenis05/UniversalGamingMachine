import { invoke } from "@tauri-apps/api/core";
import { native } from "../../backend";
export interface ReceiverStatus {
  running: boolean;
  destination: string;
  alias: string;
}
export function receiverStatus(): Promise<ReceiverStatus> {
  return native
    ? invoke("receiver_status")
    : Promise.resolve({
        running: false,
        destination: "~/Games/Incoming",
        alias: "Gaming Console",
      });
}
export function setReceiverEnabled(enabled: boolean): Promise<void> {
  return native
    ? invoke("receiver_set_enabled", { enabled })
    : Promise.reject(
        new Error("Receiving games requires the native application."),
      );
}
export function suspendMachine(): Promise<void> {
  return native
    ? invoke("suspend_machine")
    : Promise.reject(new Error("Sleep requires the native application."));
}

export function rebootMachine(): Promise<void> {
  return native
    ? invoke("reboot_machine")
    : Promise.reject(new Error("Restart requires the native application."));
}
