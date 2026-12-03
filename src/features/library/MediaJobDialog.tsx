import { useEffect, useRef, useState } from "react";
import {
  FocusContext,
  navigateByDirection,
  setFocus,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import { Focusable } from "../../components/Focusable";
import type { Action } from "../../input/policy";
import { cancelMediaJob, type MediaJob } from "./api";

const BACK_FOCUS_KEY = "media-job-back";
const DIRECTION_ACTIONS: readonly Action[] = ["up", "down", "left", "right"];
const BYTES_PER_MEBIBYTE = 1_048_576;
const PERCENTAGE_SCALE = 100;
export function MediaJobDialog({
  job,
  onClose,
  onError,
}: {
  job: MediaJob;
  onClose: () => void;
  onError: (message: string) => void;
}) {
  const { ref: containerReference, focusKey } = useFocusable({
    focusKey: "media-job-dialog",
    isFocusBoundary: true,
  });
  const [cancelling, setCancelling] = useState(false);
  const operation = useRef(false);
  const callbacks = useRef({ onClose, onError });
  callbacks.current = { onClose, onError };
  useEffect(() => {
    setFocus(BACK_FOCUS_KEY);
    const action = (event: Event) => {
      event.preventDefault();
      const input = (event as CustomEvent<Action>).detail;
      if (input === "cancel" || input === "options" || input === "home")
        callbacks.current.onClose();
      else if (input === "confirm")
        (document.activeElement as HTMLElement | null)?.click();
      else if (DIRECTION_ACTIONS.includes(input))
        navigateByDirection(input, {});
    };
    window.addEventListener("console-action", action);
    return () => window.removeEventListener("console-action", action);
  }, []);
  const cancel = async () => {
    if (operation.current) return;
    operation.current = true;
    setCancelling(true);
    try {
      await cancelMediaJob();
    } catch (error) {
      callbacks.current.onError(String(error));
    } finally {
      operation.current = false;
      setCancelling(false);
    }
  };
  const percentage = job.total_bytes
    ? Math.min(
        PERCENTAGE_SCALE,
        Math.round((job.completed_bytes / job.total_bytes) * PERCENTAGE_SCALE),
      )
    : null;
  return (
    <div className="dialog-scrim media-options-scrim">
      <FocusContext.Provider value={focusKey}>
        <section
          ref={containerReference}
          className="dialog media-options"
          role="dialog"
          aria-modal="true"
          aria-labelledby="media-job-title"
        >
          <span className="eyebrow">MEDIA OPERATION · {job.phase}</span>
          <h2 id="media-job-title">{job.operation}</h2>
          <p className="media-job-message" role="status">
            {job.message}
          </p>
          {job.phase === "running" && (
            <>
              <progress
                max={PERCENTAGE_SCALE}
                value={percentage ?? undefined}
                aria-label="Media operation progress"
              />
              <p>
                {Math.floor(job.completed_bytes / BYTES_PER_MEBIBYTE)} MiB
                {percentage === null ? " read" : ` · ${percentage}%`}
              </p>
              <Focusable
                id="media-job-cancel"
                className="library-action"
                disabled={cancelling}
                onActivate={() => void cancel()}
              >
                {cancelling ? "Cancelling…" : "Cancel operation"}
              </Focusable>
            </>
          )}
          <Focusable
            id={BACK_FOCUS_KEY}
            className="library-action"
            onActivate={onClose}
          >
            Back
          </Focusable>
        </section>
      </FocusContext.Provider>
    </div>
  );
}
