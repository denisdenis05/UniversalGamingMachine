import { useEffect, type ReactNode } from "react";
import {
  FocusContext,
  navigateByDirection,
  setFocus,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import { Focusable } from "../../components/Focusable";
import type { Action } from "../../input/policy";
import "../steam-options/steam-options.css";
const DIRECTION_ACTIONS: readonly Action[] = ["up", "down", "left", "right"];
const MENU_FOCUS_KEY = "console-actions-menu";
const BACK_FOCUS_KEY = "console-actions-back";
export function ConsoleMenu({
  title,
  children,
  onClose,
  busy = false,
}: {
  title: string;
  children: ReactNode;
  onClose: () => void;
  busy?: boolean;
}) {
  const { ref, focusKey } = useFocusable({
    focusKey: MENU_FOCUS_KEY,
    isFocusBoundary: true,
    trackChildren: true,
  });
  useEffect(() => {
    setFocus(BACK_FOCUS_KEY);
  }, []);
  useEffect(() => {
    const action = (event: Event) => {
      event.preventDefault();
      const input = (event as CustomEvent<Action>).detail;
      if (busy) return;
      if (["cancel", "options", "home"].includes(input)) onClose();
      else if (input === "confirm")
        (document.activeElement as HTMLElement | null)?.click();
      else if (DIRECTION_ACTIONS.includes(input))
        navigateByDirection(input, {});
    };
    window.addEventListener("console-action", action);
    return () => window.removeEventListener("console-action", action);
  }, [busy, onClose]);
  return (
    <div className="dialog-scrim">
      <FocusContext.Provider value={focusKey}>
        <section
          ref={ref}
          className="dialog steam-options"
          role="dialog"
          aria-modal="true"
          aria-label={title}
          aria-busy={busy}
        >
          <h2>{title}</h2>
          <div className="steam-options-list">
            {children}
            <Focusable
              id={BACK_FOCUS_KEY}
              className="steam-option"
              disabled={busy}
              onActivate={onClose}
            >
              Back
            </Focusable>
          </div>
        </section>
      </FocusContext.Provider>
    </div>
  );
}
