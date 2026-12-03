import { useRef, useState } from "react";
import { Focusable } from "../../components/Focusable";
import { suspendMachine } from "./api";
export function PowerButton({
  id,
  className,
  onError,
  disabled = false,
}: {
  id: string;
  className: string;
  onError: (message: string) => void;
  disabled?: boolean;
}) {
  const pending = useRef(false);
  const [busy, setBusy] = useState(false);
  const suspend = async () => {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    try {
      await suspendMachine();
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
      onActivate={() => void suspend()}
    >
      {busy ? "Preparing sleep…" : "Stop machine"}
    </Focusable>
  );
}
