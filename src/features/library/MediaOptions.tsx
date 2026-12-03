import { useEffect, useRef, useState } from "react";
import {
  FocusContext,
  navigateByDirection,
  setFocus,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import { Focusable } from "../../components/Focusable";
import { Glyph } from "../../components/Glyph";
import type { Action } from "../../input/policy";
import {
  identifyMedia,
  verifyMedia,
  importMedia,
  ejectMedia,
  emulatorPlatforms,
  type EmulatorPlatform,
  type LibraryEntry,
} from "./api";

const PLATFORMS_PER_PAGE = 6;
const DIRECTION_ACTIONS: readonly Action[] = ["up", "down", "left", "right"];
const BACK_FOCUS_KEY = "media-options-back";
const DIALOG_FOCUS_KEY = "media-options-dialog";

export function MediaOptions({
  entry,
  onClose,
  onError,
  onChanged,
  onOperationStarted,
}: {
  entry: LibraryEntry;
  onClose: () => void;
  onError: (message: string) => void;
  onChanged: () => void;
  onOperationStarted: () => void;
}) {
  const { ref: containerReference, focusKey } = useFocusable({
    focusKey: DIALOG_FOCUS_KEY,
    isFocusBoundary: true,
  });
  const [platforms, setPlatforms] = useState<EmulatorPlatform[]>([]);
  const [choosing, setChoosing] = useState(!entry.platform && !entry.optical);
  const [page, setPage] = useState(0);
  const [busy, setBusy] = useState(false);
  const operation = useRef(false);
  const callbacks = useRef({ onClose, onError, onChanged, onOperationStarted });
  callbacks.current = { onClose, onError, onChanged, onOperationStarted };
  useEffect(() => {
    let disposed = false;
    void emulatorPlatforms()
      .then((platforms) => {
        if (!disposed) setPlatforms(platforms);
      })
      .catch((error) => {
        if (!disposed) {
          callbacks.current.onClose();
          callbacks.current.onError(String(error));
        }
      });
    const action = (event: Event) => {
      event.preventDefault();
      if (operation.current) return;
      const input = (event as CustomEvent<Action>).detail;
      if (input === "cancel" || input === "options" || input === "home")
        callbacks.current.onClose();
      else if (input === "confirm")
        (document.activeElement as HTMLElement | null)?.click();
      else if (DIRECTION_ACTIONS.includes(input))
        navigateByDirection(input, {});
    };
    window.addEventListener("console-action", action);
    return () => {
      disposed = true;
      window.removeEventListener("console-action", action);
    };
  }, []);
  useEffect(() => {
    setFocus(BACK_FOCUS_KEY);
  }, [choosing, page]);
  const perform = async (
    operationFunction: () => Promise<void>,
    background = false,
  ) => {
    if (operation.current) return;
    operation.current = true;
    setBusy(true);
    try {
      await operationFunction();
      callbacks.current.onChanged();
      callbacks.current.onClose();
      if (background) callbacks.current.onOperationStarted();
    } catch (error) {
      callbacks.current.onClose();
      callbacks.current.onError(String(error));
    } finally {
      operation.current = false;
      setBusy(false);
    }
  };
  const pages = Math.ceil(platforms.length / PLATFORMS_PER_PAGE);
  return (
    <div className="dialog-scrim media-options-scrim">
      <FocusContext.Provider value={focusKey}>
        <section
          ref={containerReference}
          className="dialog media-options"
          role="dialog"
          aria-modal="true"
          aria-labelledby="media-options-title"
          aria-busy={busy}
        >
          <span className="eyebrow">
            {choosing ? "CHOOSE PLATFORM" : "MEDIA OPTIONS"}
          </span>
          <h2 id="media-options-title">{entry.title}</h2>
          {choosing ? (
            <>
              <div className="media-platforms">
                {platforms
                  .slice(
                    page * PLATFORMS_PER_PAGE,
                    (page + 1) * PLATFORMS_PER_PAGE,
                  )
                  .map((platform) => (
                    <Focusable
                      key={platform.id}
                      id={`media-platform-${platform.id}`}
                      className="library-action"
                      disabled={busy}
                      onActivate={() =>
                        void perform(() => identifyMedia(entry.id, platform.id))
                      }
                    >
                      {platform.label}
                      {platform.experimental ? " · Experimental" : ""}
                    </Focusable>
                  ))}
              </div>
              {pages > 1 && (
                <div className="media-platform-pagination">
                  <Focusable
                    id="media-platform-previous"
                    className="library-action"
                    disabled={busy || page === 0}
                    onActivate={() =>
                      setPage((previousPage) => previousPage - 1)
                    }
                  >
                    Previous platforms
                  </Focusable>
                  <span>
                    {page + 1} / {pages}
                  </span>
                  <Focusable
                    id="media-platform-next"
                    className="library-action"
                    disabled={busy || page + 1 >= pages}
                    onActivate={() =>
                      setPage((previousPage) => previousPage + 1)
                    }
                  >
                    Next platforms
                  </Focusable>
                </div>
              )}
            </>
          ) : (
            <div className="media-options-actions">
              <p>
                {entry.platform_label} ·{" "}
                {entry.engine ?? "No emulator selected"}
              </p>
              <p className="media-evidence">
                {entry.unavailable_reason ?? entry.evidence}
              </p>
              {entry.optical ? (
                <>
                  <Focusable
                    id="media-import"
                    className="library-action"
                    disabled={busy}
                    onActivate={() =>
                      void perform(() => importMedia(entry.id), true)
                    }
                  >
                    Import disc to storage
                  </Focusable>
                  <Focusable
                    id="media-eject"
                    className="library-action"
                    disabled={busy}
                    onActivate={() => void perform(() => ejectMedia(entry.id))}
                  >
                    Eject disc
                  </Focusable>
                </>
              ) : (
                <>
                  <Focusable
                    id="media-verify"
                    className="library-action"
                    disabled={busy}
                    onActivate={() =>
                      void perform(() => verifyMedia(entry.id), true)
                    }
                  >
                    Verify media / find identical copies
                  </Focusable>
                  <Focusable
                    id="media-identify"
                    className="library-action"
                    disabled={busy}
                    onActivate={() => setChoosing(true)}
                  >
                    Choose platform
                  </Focusable>
                  <Focusable
                    id="media-auto"
                    className="library-action"
                    disabled={busy}
                    onActivate={() =>
                      void perform(() => identifyMedia(entry.id, null))
                    }
                  >
                    Use automatic detection
                  </Focusable>
                </>
              )}
            </div>
          )}
          <Focusable
            id={BACK_FOCUS_KEY}
            className="library-action"
            disabled={busy}
            onActivate={onClose}
          >
            <Glyph button="circle" /> Back
          </Focusable>
          {busy && <p role="status">Updating media…</p>}
        </section>
      </FocusContext.Provider>
    </div>
  );
}
