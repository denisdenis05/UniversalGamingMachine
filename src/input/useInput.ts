import { useEffect, useRef } from "react";
import { native, subscribe } from "../backend";
import { InputPolicy, type Action, type Frame } from "./policy";
export function useInput(
  onAction: (action: Action) => void,
  onBrowserPads: (names: string[]) => void,
) {
  const handler = useRef(onAction);
  handler.current = onAction;
  const status = useRef(onBrowserPads);
  status.current = onBrowserPads;
  useEffect(() => {
    const policy = new InputPolicy();
    let frame: Frame = { buttons: [], x: 0, y: 0 };
    let focused = document.hasFocus();
    let neutralRequired = true;
    let raf = 0;
    let disposed = false;
    let unsubscribe = () => {};
    void subscribe<Frame>("controller-frame", (value) => {
      frame = value;
    }).then((fn) => {
      if (disposed) fn();
      else unsubscribe = fn;
    });
    document.documentElement.dataset.shellFocused = String(focused);
    const focus = () => {
      document.documentElement.dataset.shellFocused = "true";
      focused = true;
      policy.reset();
      neutralRequired = true;
    };
    const blur = () => {
      document.documentElement.dataset.shellFocused = "false";
      focused = false;
      policy.reset();
      frame = { buttons: [], x: 0, y: 0 };
      neutralRequired = true;
    };
    const key = (event: KeyboardEvent) => {
      if (event.repeat || !focused) return;
      const action = (
        {
          q: "previous",
          e: "next",
          Escape: "cancel",
          Home: "home",
          F10: "options",
        } as Record<string, Action>
      )[event.key];
      if (action) {
        event.preventDefault();
        handler.current(action);
      }
    };
    let names = "";
    const tick = (time: number) => {
      if (!native) {
        const pads = Array.from(navigator.getGamepads?.() ?? []).filter(
          (p): p is Gamepad => p !== null && p.connected,
        );
        const nextNames = pads.map((p) => p.id).join("|");
        if (nextNames !== names) {
          names = nextNames;
          status.current(pads.map((p) => p.id));
          neutralRequired = true;
        }
        const pad =
          pads.find(
            (p) =>
              p.buttons.some((b) => b.pressed) ||
              p.axes.some((a) => Math.abs(a) > 0.25),
          ) ?? pads[0];
        const mapping: [number, Action][] = [
          [0, "confirm"],
          [1, "cancel"],
          [4, "previous"],
          [5, "next"],
          [9, "options"],
          [12, "up"],
          [13, "down"],
          [14, "left"],
          [15, "right"],
          [16, "home"],
        ];
        frame =
          pad?.mapping === "standard"
            ? {
                buttons: mapping
                  .filter(([i]) => pad.buttons[i]?.pressed)
                  .map(([, a]) => a),
                x: pad.axes[0] ?? 0,
                y: pad.axes[1] ?? 0,
              }
            : { buttons: [], x: 0, y: 0 };
      }
      if (focused && document.visibilityState === "visible") {
        if (
          neutralRequired &&
          frame.buttons.length === 0 &&
          Math.max(Math.abs(frame.x), Math.abs(frame.y)) < 0.25
        )
          neutralRequired = false;
        if (!neutralRequired)
          for (const action of policy.step(frame, time))
            handler.current(action);
      }
      raf = requestAnimationFrame(tick);
    };
    window.addEventListener("focus", focus);
    window.addEventListener("blur", blur);
    window.addEventListener("keydown", key);
    raf = requestAnimationFrame(tick);
    return () => {
      disposed = true;
      unsubscribe();
      cancelAnimationFrame(raf);
      window.removeEventListener("focus", focus);
      window.removeEventListener("blur", blur);
      window.removeEventListener("keydown", key);
    };
  }, []);
}
