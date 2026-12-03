import { useEffect, useRef, useState } from "react";
import {
  FocusContext,
  navigateByDirection,
  setFocus,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import { invoke } from "@tauri-apps/api/core";
import { native } from "../../backend";
import { Focusable } from "../../components/Focusable";
import { Glyph } from "../../components/Glyph";
import type { Action } from "../../input/policy";
import "./steam-options.css";
import { PowerButton } from "../console-actions/PowerButton";

export function SteamOptions({
  index,
  name,
  onClose,
  onError,
}: {
  index: number;
  name: string;
  onClose: () => void;
  onError: (message: string) => void;
}) {
  const { ref, focusKey } = useFocusable({
    focusKey: "STEAM_OPTIONS",
    isFocusBoundary: true,
    preferredChildFocusKey: "steam-options-back",
    trackChildren: true,
  });
  const [busy, setBusy] = useState(false);
  const closing = useRef(false);
  const callbacks = useRef({ onClose, onError });
  callbacks.current = { onClose, onError };
  useEffect(() => {
    // Opening Options never selects the destructive action by default.
    setFocus("steam-options-back");
    const action = (event: Event) => {
      const input = (event as CustomEvent<Action>).detail;
      // Consume every controller action, including shoulder tab switches, so
      // the underlying screen cannot launch or change while this dialog is open.
      event.preventDefault();
      if (closing.current) return;
      if (input === "cancel" || input === "options" || input === "home") {
        callbacks.current.onClose();
      } else if (input === "confirm") {
        (document.activeElement as HTMLElement | null)?.click();
      } else if (["up", "down", "left", "right"].includes(input)) {
        navigateByDirection(input, {});
      }
    };
    window.addEventListener("console-action", action);
    return () => window.removeEventListener("console-action", action);
  }, []);
  const forceClose = async () => {
    if (closing.current) return;
    closing.current = true;
    setBusy(true);
    try {
      if (!native)
        throw new Error("Force close is available in the native application.");
      await invoke<string>("force_close_steam", { index });
      callbacks.current.onClose();
    } catch (error) {
      callbacks.current.onClose();
      callbacks.current.onError(
        error instanceof Error ? error.message : String(error),
      );
    } finally {
      closing.current = false;
      setBusy(false);
    }
  };
  return (
    <div className="dialog-scrim steam-options-scrim">
      <FocusContext.Provider value={focusKey}>
        <section
          ref={ref}
          className="dialog steam-options"
          role="dialog"
          aria-modal="true"
          aria-labelledby="steam-options-title"
          aria-busy={busy}
        >
          <span className="eyebrow">STEAM OPTIONS</span>
          <h2 id="steam-options-title">{name}</h2>
          <div className="steam-options-list">
            <Focusable
              id="steam-options-force"
              className="steam-option steam-option-danger"
              disabled={busy}
              onActivate={() => void forceClose()}
            >
              Force close steam
            </Focusable>
            <PowerButton
              id="steam-options-sleep"
              className="steam-option"
              disabled={busy}
              onError={(message) => {
                onClose();
                onError(message);
              }}
            />
            <PowerButton
              id="steam-options-restart"
              action="reboot"
              className="steam-option"
              onError={(message) => {
                onClose();
                onError(message);
              }}
              disabled={busy}
            />
            <Focusable
              id="steam-options-back"
              className="steam-option"
              disabled={busy}
              onActivate={onClose}
            >
              <Glyph button="circle" /> Back
            </Focusable>
          </div>
          {busy && <p role="status">Closing {name}…</p>}
        </section>
      </FocusContext.Provider>
    </div>
  );
}
