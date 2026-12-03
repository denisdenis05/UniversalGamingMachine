import { useCallback, useEffect, useRef, useState } from "react";
import {
  getCurrentFocusKey,
  setFocus,
} from "@noriginmedia/norigin-spatial-navigation";
import { Focusable } from "../../components/Focusable";
import { Glyph } from "../../components/Glyph";
import {
  libraryLaunch,
  libraryList,
  refreshMedia,
  mediaJobStatus,
  type MediaJob,
  type LibraryEntry,
  type LibrarySnapshot,
} from "./api";
import { subscribe } from "../../backend";
import { MediaJobDialog } from "./MediaJobDialog";
import { MediaOptions } from "./MediaOptions";
import type { Action } from "../../input/policy";
import "./library.css";
import { LibraryActions } from "../console-actions/LibraryActions";
const PAGE_SIZE = 6;
const MEDIA_JOB_POLL_MILLISECONDS = 500;
export function LibraryPage({
  names,
  onError,
}: {
  names: [string, string];
  onError: (message: string) => void;
}) {
  const [library, setLibrary] = useState<LibrarySnapshot>({
    entries: [],
    path: "",
  });
  const [actionsOpen, setActionsOpen] = useState(false);
  const actionsReturnFocus = useRef("library-refresh");
  const [loading, setLoading] = useState(true);
  const [page, setPage] = useState(0);
  const [selectedMedia, setSelectedMedia] = useState<LibraryEntry | null>(null);
  const [job, setJob] = useState<MediaJob | null>(null);
  const [showJob, setShowJob] = useState(false);
  const [opening, setOpening] = useState<string | null>(null);
  const alive = useRef(true);
  const reportError = useRef(onError);
  reportError.current = onError;
  const launching = useRef(false);
  const previousPage = useRef(page);
  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const next = await libraryList();
      if (!alive.current) return;
      setLibrary(next);
      setPage((currentPage) =>
        Math.min(
          currentPage,
          Math.max(0, Math.ceil(next.entries.length / PAGE_SIZE) - 1),
        ),
      );
    } catch (error) {
      if (alive.current) reportError.current(String(error));
    } finally {
      if (alive.current) setLoading(false);
    }
  }, []);
  useEffect(() => {
    let disposed = false;
    const update = () => {
      void mediaJobStatus()
        .then((next) => {
          if (!disposed) setJob(next);
        })
        .catch(() => {});
    };
    update();
    const interval = window.setInterval(update, MEDIA_JOB_POLL_MILLISECONDS);
    return () => {
      disposed = true;
      window.clearInterval(interval);
    };
  }, []);
  useEffect(() => {
    alive.current = true;
    void refresh();
    const unsubscribe = subscribe("library-changed", () => {
      void libraryList()
        .then((next) => {
          if (alive.current) {
            setLibrary(next);
            setPage((currentPage) =>
              Math.min(
                currentPage,
                Math.max(0, Math.ceil(next.entries.length / PAGE_SIZE) - 1),
              ),
            );
          }
        })
        .catch((error) => {
          if (alive.current) reportError.current(String(error));
        });
    });
    return () => {
      void unsubscribe.then((unsubscribe) => unsubscribe());
      alive.current = false;
    };
  }, [refresh]);
  useEffect(() => {
    const pageChanged = previousPage.current !== page;
    previousPage.current = page;
    if (loading || selectedMedia || showJob || actionsOpen) return;
    const activeElement = document.activeElement as HTMLElement | null;
    if (
      !pageChanged &&
      activeElement?.dataset.focusKey?.startsWith("library-") &&
      document.contains(activeElement)
    )
      return;
    setFocus(
      library.entries[page * PAGE_SIZE]
        ? `library-${library.entries[page * PAGE_SIZE].id}`
        : "library-refresh",
    );
  }, [loading, page, library, selectedMedia, showJob, actionsOpen]);
  const open = async (id: string) => {
    if (launching.current) return;
    launching.current = true;
    setOpening(id);
    try {
      await libraryLaunch(id);
    } catch (error) {
      if (alive.current) reportError.current(String(error));
    } finally {
      launching.current = false;
      if (alive.current) setOpening(null);
    }
  };
  useEffect(() => {
    const action = (event: Event) => {
      if (
        showJob ||
        selectedMedia ||
        actionsOpen ||
        opening ||
        (event as CustomEvent<Action>).detail !== "options"
      )
        return;
      const focus = getCurrentFocusKey();
      const entry = library.entries.find(
        (entry) => `library-${entry.id}` === focus && entry.platform_label,
      );
      if (event.defaultPrevented) return;
      const selectedEntry = library.entries.find(
        (candidate) => `library-${candidate.id}` === focus,
      );
      if (selectedEntry) {
        if (entry) {
          event.preventDefault();
          setSelectedMedia(entry);
        }
      } else {
        event.preventDefault();
        actionsReturnFocus.current = focus;
        setActionsOpen(true);
      }
    };
    window.addEventListener("console-action", action);
    return () => window.removeEventListener("console-action", action);
  }, [library, selectedMedia, showJob, actionsOpen, opening]);
  const closeMedia = () => {
    const identifier = selectedMedia?.id;
    setSelectedMedia(null);
    if (identifier)
      requestAnimationFrame(() => setFocus(`library-${identifier}`));
  };
  const sourceName = (source: "steam1" | "steam2" | "local") =>
    source === "local"
      ? "Local application"
      : `Steam ${names[source === "steam1" ? 0 : 1]}`;
  const pages = Math.ceil(library.entries.length / PAGE_SIZE);
  return (
    <div className="library-page">
      {actionsOpen && (
        <LibraryActions
          onError={(message) => {
            setActionsOpen(false);
            onError(message);
          }}
          onClose={() => {
            setActionsOpen(false);
            requestAnimationFrame(() => setFocus(actionsReturnFocus.current));
          }}
        />
      )}
      {showJob && job && (
        <MediaJobDialog
          job={job}
          onError={onError}
          onClose={() => {
            setShowJob(false);
            requestAnimationFrame(() => setFocus("library-job"));
          }}
        />
      )}
      {selectedMedia && (
        <MediaOptions
          entry={selectedMedia}
          onClose={closeMedia}
          onError={onError}
          onOperationStarted={() => {
            void mediaJobStatus().then((next) => {
              setJob(next);
              setShowJob(!!next);
            });
          }}
          onChanged={() => {
            void refreshMedia();
          }}
        />
      )}
      <div className="library-heading">
        <div>
          <span className="eyebrow">READY WHEN YOU ARE</span>
          <h1>Library</h1>
        </div>
        <Focusable
          id="library-refresh"
          className="library-action"
          disabled={loading || !!opening}
          onActivate={() => {
            void refreshMedia();
            void refresh();
          }}
        >
          Refresh
        </Focusable>
      </div>
      {job && job.phase !== "idle" && (
        <Focusable
          id="library-job"
          className="library-action media-job-summary"
          disabled={!!selectedMedia || showJob}
          onActivate={() => setShowJob(true)}
        >
          {job.operation} · {job.phase} · View progress
        </Focusable>
      )}
      {library.diagnostics && library.diagnostics.length > 0 && (
        <p className="library-diagnostics" role="status">
          {job && job.phase !== "idle" && (
            <Focusable
              id="library-job"
              className="library-action media-job-summary"
              disabled={!!selectedMedia || showJob}
              onActivate={() => setShowJob(true)}
            >
              {job.operation} · {job.phase} · View progress
            </Focusable>
          )}
          {library.diagnostics[0]}
        </p>
      )}
      {library.scanning && (
        <span className="library-scanning" role="status">
          Identifying media…
        </span>
      )}
      {loading ? (
        <p className="library-empty" role="status">
          Reading your Library…
        </p>
      ) : library.entries.length === 0 ? (
        <div className="library-empty">
          <h2>Your collection starts here.</h2>
          <p>
            Add your own launchers to <code>{library.path}</code>, then choose
            Refresh.
          </p>
          <p className="library-note">
            Games in your configured import folders appear automatically.
            Configure emulators in emulators.toml.
          </p>
        </div>
      ) : (
        <>
          <div className="library-grid">
            {library.entries
              .slice(page * PAGE_SIZE, (page + 1) * PAGE_SIZE)
              .map((entry) => (
                <Focusable
                  key={entry.id}
                  id={`library-${entry.id}`}
                  className={`library-game ${entry.available ? "" : "library-unavailable"}`}
                  disabled={!!opening || !!selectedMedia || showJob}
                  onActivate={() =>
                    !entry.platform && entry.platform_label && !entry.optical
                      ? setSelectedMedia(entry)
                      : entry.available
                        ? void open(entry.id)
                        : onError(
                            entry.unavailable_reason ??
                              "This game is unavailable",
                          )
                  }
                >
                  <span className="library-source">
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                      <path d="M7 5h10c2 0 3 2 4 6l1 5c.5 3-2 4-4 2l-3-3H9l-3 3c-2 2-4.5 1-4-2l1-5c1-4 2-6 4-6Z" />
                      <path d="M7 8v5m-2.5-2.5h5m7-2v1m2 2v1" />
                    </svg>
                    {entry.platform_label ?? sourceName(entry.source)}
                    {entry.optical ? " · Disc" : ""}
                  </span>
                  <strong>{entry.title}</strong>
                  {entry.engine && (
                    <span className="library-engine">
                      {entry.engine}
                      {entry.experimental ? " · Experimental" : ""}
                    </span>
                  )}
                  <span className="library-availability">
                    {opening === entry.id ? (
                      "Opening…"
                    ) : entry.available ? (
                      <>
                        <Glyph button="cross" /> Play
                      </>
                    ) : (
                      entry.unavailable_reason
                    )}
                  </span>
                </Focusable>
              ))}
          </div>
          <div className="library-pagination">
            <span>
              {library.entries.length}{" "}
              {library.entries.length === 1 ? "game" : "games"} · Options for
              media
            </span>
            {pages > 1 && (
              <>
                <Focusable
                  id="library-prev"
                  className="library-action"
                  disabled={page === 0 || !!opening}
                  onActivate={() => setPage((p) => p - 1)}
                >
                  Previous
                </Focusable>
                <span>
                  {page + 1} / {pages}
                </span>
                <Focusable
                  id="library-next"
                  className="library-action"
                  disabled={page + 1 >= pages || !!opening}
                  onActivate={() => setPage((p) => p + 1)}
                >
                  Next
                </Focusable>
              </>
            )}
          </div>
        </>
      )}
    </div>
  );
}
