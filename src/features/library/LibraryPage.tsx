import { useCallback, useEffect, useRef, useState } from "react";
import { setFocus } from "@noriginmedia/norigin-spatial-navigation";
import { Focusable } from "../../components/Focusable";
import { Glyph } from "../../components/Glyph";
import { libraryLaunch, libraryList, type LibrarySnapshot } from "./api";
import "./library.css";
const PAGE_SIZE = 6;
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
  const [loading, setLoading] = useState(true);
  const [page, setPage] = useState(0);
  const [opening, setOpening] = useState<string | null>(null);
  const alive = useRef(true);
  const reportError = useRef(onError);
  reportError.current = onError;
  const launching = useRef(false);
  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const next = await libraryList();
      if (!alive.current) return;
      setLibrary(next);
      setPage(0);
    } catch (error) {
      if (alive.current) reportError.current(String(error));
    } finally {
      if (alive.current) setLoading(false);
    }
  }, []);
  useEffect(() => {
    alive.current = true;
    void refresh();
    return () => {
      alive.current = false;
    };
  }, [refresh]);
  useEffect(() => {
    if (!loading)
      setFocus(
        library.entries[page * PAGE_SIZE]
          ? `library-${library.entries[page * PAGE_SIZE].id}`
          : "library-refresh",
      );
  }, [loading, page, library]);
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
  const sourceName = (source: "steam1" | "steam2" | "local") =>
    source === "local"
      ? "Local application"
      : `Steam ${names[source === "steam1" ? 0 : 1]}`;
  const pages = Math.ceil(library.entries.length / PAGE_SIZE);
  return (
    <div className="library-page">
      <div className="library-heading">
        <div>
          <span className="eyebrow">READY WHEN YOU ARE</span>
          <h1>Library</h1>
        </div>
        <Focusable
          id="library-refresh"
          className="library-action"
          disabled={loading || !!opening}
          onActivate={() => void refresh()}
        >
          Refresh
        </Focusable>
      </div>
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
            Only your configured games appear here. Automatic discovery is
            coming later.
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
                  disabled={!!opening}
                  onActivate={() =>
                    entry.available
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
                    {sourceName(entry.source)}
                  </span>
                  <strong>{entry.title}</strong>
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
              {library.entries.length === 1 ? "game" : "games"}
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
