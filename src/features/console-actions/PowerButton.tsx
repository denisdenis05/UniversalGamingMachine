import { useRef, useState } from "react";
import { Focusable } from "../../components/Focusable";
import { rebootMachine, suspendMachine } from "./api";

const POWER_ACTIONS = {
  sleep: {
    label: "Stop machine",
    pendingLabel: "Preparing sleep…",
    execute: suspendMachine,
  },
  reboot: {
    label: "Restart system",
    pendingLabel: "Restarting…",
    execute: rebootMachine,
  },
} as const;
export function PowerButton({
  id,
  className,
  onError,
  disabled = false,
  action = "sleep",
}: {
  id: string;
  className: string;
  onError: (message: string) => void;
  disabled?: boolean;
  action?: keyof typeof POWER_ACTIONS;
}) {
  const selectedAction = POWER_ACTIONS[action];
  const pending = useRef(false);
  const [busy, setBusy] = useState(false);
  const activate = async () => {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    try {
      await selectedAction.execute();
    } catch (error) {
      onError(error instanceof Error ? error.message : String(error));
    } finally {
      pending.current = false;
      setBusy(false);
    }
  };
  return (
    <Focusable
      id={id}
      className={className}
      disabled={disabled || busy}
      onActivate={() => void activate()}
    >
      {busy ? selectedAction.pendingLabel : selectedAction.label}
    </Focusable>
  );
}
