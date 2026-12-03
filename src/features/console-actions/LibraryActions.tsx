import { useCallback, useEffect, useRef, useState } from "react";
import { setFocus } from "@noriginmedia/norigin-spatial-navigation";
import { Focusable } from "../../components/Focusable";
import { ConsoleMenu } from "./ConsoleMenu";
import { PowerButton } from "./PowerButton";
import { receiverStatus, setReceiverEnabled, type ReceiverStatus } from "./api";
const STATUS_POLL_MILLISECONDS = 1000;
export function LibraryActions({
  onClose,
  onError,
}: {
  onClose: () => void;
  onError: (message: string) => void;
}) {
  const [receiving, setReceiving] = useState(false);
  const [status, setStatus] = useState<ReceiverStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  const pending = useRef(false);
  useEffect(() => {
    setFocus("console-actions-back");
  }, [receiving]);
  const refresh = useCallback(async () => {
    setStatus(await receiverStatus());
  }, []);
  useEffect(() => {
    let disposed = false;
    const update = () =>
      void receiverStatus()
        .then((next) => {
          if (!disposed) setStatus(next);
        })
        .catch((error) => {
          if (!disposed) setMessage(String(error));
        });
    update();
    const interval = window.setInterval(update, STATUS_POLL_MILLISECONDS);
    return () => {
      disposed = true;
      window.clearInterval(interval);
    };
  }, []);
  const toggle = async (enabled: boolean) => {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setMessage("");
    try {
      await setReceiverEnabled(enabled);
      await refresh();
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      pending.current = false;
      setBusy(false);
    }
  };
  return (
    <ConsoleMenu
      title={receiving ? "Receive games with LocalSend" : "Library options"}
      onClose={onClose}
      busy={busy}
    >
      {receiving ? (
        <>
          <p>
            Open LocalSend on your phone or PC on the same network. Send files
            to <strong>{status?.alias ?? "Gaming Console"}</strong>.
          </p>
          <p>Save to: {status?.destination ?? "Games/Incoming"}</p>
          <p role="status">
            {status?.running
              ? "Receiving is on. Nearby devices can send files without confirmation. Stop receiving when finished."
              : "Receiving is off."}
          </p>
          <Focusable
            id="receiver-toggle"
            className="steam-option"
            disabled={busy || !status}
            onActivate={() => void toggle(!status?.running)}
          >
            {status?.running ? "Stop receiving" : "Start receiving"}
          </Focusable>
          <p>
            Back leaves receiving running. Games appear in the Library after
            transfer; compressed archives need extraction.
          </p>
          {message && <p role="alert">{message}</p>}
        </>
      ) : (
        <>
          <Focusable
            id="library-receive"
            className="steam-option"
            onActivate={() => setReceiving(true)}
          >
            Receive games · LocalSend{status?.running ? " · On" : ""}
          </Focusable>
          <PowerButton
            id="library-sleep"
            className="steam-option"
            onError={onError}
          />
          <PowerButton
            id="library-restart"
            action="reboot"
            className="steam-option"
            onError={onError}
          />
          <p>Stop machine puts the PC to sleep and keeps applications open.</p>
        </>
      )}
    </ConsoleMenu>
  );
}
