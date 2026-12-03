import { useCallback, useEffect, useRef, useState } from "react";
import {
  FocusContext,
  init,
  navigateByDirection,
  setFocus,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import { motion, useReducedMotion } from "motion/react";
import {
  configuration,
  controllerStatus,
  defaults,
  launch,
  native,
  subscribe,
  type ControllerStatus,
} from "./backend";
import { SteamOptions } from "./features/steam-options/SteamOptions";
import { DialogSurface } from "./components/DialogSurface";
import { LibraryPage } from "./features/library/LibraryPage";
import { SettingsPage } from "./features/settings/SettingsPage";
import { Focusable } from "./components/Focusable";
import { Glyph } from "./components/Glyph";
import { useInput } from "./input/useInput";
import { wrapTab, type Action } from "./input/policy";
init({
  shouldFocusDOMNode: true,
  shouldUseNativeEvents: false,
  distanceCalculationMethod: "center",
});

export default function App() {
  const { ref, focusKey } = useFocusable({
    focusKey: "ROOT",
    trackChildren: true,
  });
  const [config, setConfig] = useState(defaults);
  const [ready, setReady] = useState(false);
  const [tab, setTab] = useState(0);
  const [controllers, setControllers] = useState<ControllerStatus>({
    names: [],
    error: null,
  });
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [optionsOpen, setOptionsOpen] = useState(false);
  const closeOptions = useCallback(() => {
    setOptionsOpen(false);
    setFocus("launch");
  }, []);
  const [configError, setConfigError] = useState(false);
  const launching = useRef(false);
  const reduced = useReducedMotion();
  const tabs = [
    `Steam ${config.names[0]}`,
    `Steam ${config.names[1]}`,
    "Library",
    "Settings",
  ];
  useEffect(() => {
    let disposed = false;
    configuration()
      .then((c) => {
        if (!disposed) setConfig(c);
      })
      .catch((e) => {
        if (!disposed) {
          setConfigError(true);
          setError(String(e));
        }
      })
      .finally(() => {
        if (!disposed) setReady(true);
      });
    void controllerStatus().then((s) => {
      if (!disposed) setControllers(s);
    });
    const listeners = [
      subscribe<ControllerStatus>("controller-status", (s) =>
        setControllers(s),
      ),
      subscribe<string>("launch-error", (s) => setError(s)),
    ];
    return () => {
      disposed = true;
      for (const listener of listeners) void listener.then((fn) => fn());
    };
  }, []);
  useEffect(() => {
    if (ready) setFocus(error ? "dismiss" : tab < 2 ? "launch" : `tab-${tab}`);
  }, [tab, error, ready]);
  const open = useCallback(async () => {
    if (launching.current || tab > 1 || !ready || configError) return;
    launching.current = true;
    setBusy(true);
    try {
      await launch(tab);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
      launching.current = false;
    }
  }, [tab, ready, configError]);
  const action = (input: Action) => {
    if (!ready) return;
    if (
      !error &&
      !window.dispatchEvent(
        new CustomEvent("console-action", {
          detail: input,
          cancelable: true,
        }),
      )
    )
      return;
    if (error) {
      if (input === "confirm" || input === "cancel" || input === "home")
        setError(null);
      return;
    }
    if (input === "home" || input === "cancel") {
      setFocus(
        input === "cancel" ? `tab-${tab}` : tab < 2 ? "launch" : `tab-${tab}`,
      );
      return;
    }
    if (input === "previous" || input === "next") {
      if (!busy) setTab((t) => wrapTab(t, input === "next" ? 1 : -1));
      return;
    }
    if (input === "confirm") {
      (document.activeElement as HTMLElement | null)?.click();
      return;
    }
    if (input === "options") {
      if (tab < 2 && !busy) setOptionsOpen(true);
      return;
    }
    navigateByDirection(input, {});
  };
  useInput(action, (names) => setControllers({ names, error: null }));
  return (
    <FocusContext.Provider value={focusKey}>
      <div ref={ref} className="console" data-tab={tab}>
        <div className="atmosphere" aria-hidden="true">
          <div className="ambient ambient-one" />
          <div className="ambient ambient-two" />
          <div className="horizon" />
        </div>
        <header className="topbar">
          <nav className="tabs" role="tablist" aria-label="Main navigation">
            <span className="shoulder">
              <Glyph button="l1" />
            </span>
            {tabs.map((name, i) => (
              <Focusable
                key={i}
                id={`tab-${i}`}
                role="tab"
                disabled={!!error || optionsOpen}
                selected={tab === i}
                className={`tab ${tab === i ? "active" : ""}`}
                onActivate={() => !busy && setTab(i)}
              >
                {name}
              </Focusable>
            ))}
            <span className="shoulder">
              <Glyph button="r1" />
            </span>
          </nav>
          <span
            className="connection"
            aria-label={
              controllers.names.length
                ? "Controller connected"
                : "No controller connected"
            }
          >
            <span
              className={`status-dot ${controllers.names.length ? "connected" : ""}`}
            />
            <svg viewBox="0 0 32 22" aria-hidden="true">
              <path d="M9 3h14c3 0 4 3 5 7l1 5c1 4-2 5-4 3l-4-4H11l-4 4c-2 2-5 1-4-3l1-5c1-4 2-7 5-7Z" />
              <path d="M8 8v6m-3-3h6m11-3v1m4 3v1" />
            </svg>
          </span>
        </header>
        <main id="screen" role="tabpanel" aria-label={tabs[tab]}>
          <motion.section
            key={tab}
            className={`screen screen-${tab}`}
            initial={{ opacity: 1, y: reduced ? 0 : 12 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: reduced ? 0 : -8 }}
            transition={{ duration: reduced ? 0 : 0.22 }}
          >
            {tab < 2 ? (
              <Focusable
                id="launch"
                disabled={!ready || configError || !!error || optionsOpen}
                onActivate={() => void open()}
                className={`launch-prompt ${busy ? "launching" : ""}`}
              >
                <span>
                  Press <Glyph button="cross" /> to open{" "}
                  <strong>{tabs[tab]}</strong>
                </span>
                <span className="prompt-line" aria-hidden="true" />
              </Focusable>
            ) : tab === 2 ? (
              <LibraryPage names={config.names} onError={setError} />
            ) : (
              <SettingsPage config={config} controllers={controllers} />
            )}
          </motion.section>
        </main>
        <footer className="footer">
          <div className="hint">
            <Glyph button="cross" />
            <span>Confirm</span>
          </div>
          <div className="hint">
            <Glyph button="circle" />
            <span>Back</span>
          </div>
          <div className="hint home-hint">
            <Glyph button="ps" />
            <span>Home</span>
          </div>
          {tab < 3 && (
            <div className="hint">
              <Glyph button="options" />
              <span>Options</span>
            </div>
          )}
          <span className="identity">
            ORBIT<span className="identity-dot"> / </span>GAMING CONSOLE
          </span>
        </footer>
        <div className="live-region" role="status" aria-live="polite">
          {busy ? `Opening ${tabs[tab]}` : ""}
        </div>
        {busy && (
          <div className="launch-status" role="status">
            <span className="spinner" />
            Opening {tabs[tab]}…
          </div>
        )}
        {optionsOpen && tab < 2 && (
          <SteamOptions
            index={tab}
            name={tabs[tab]}
            onClose={closeOptions}
            onError={setError}
          />
        )}
        {error && (
          <div className="dialog-scrim">
            <DialogSurface>
              <span className="eyebrow">SOMETHING NEEDS ATTENTION</span>
              <h2 id="error-title">Unable to continue</h2>
              <p id="error-description">{error}</p>
              <Focusable
                id="dismiss"
                className="dismiss"
                onActivate={() => setError(null)}
              >
                <Glyph button="circle" /> Dismiss
              </Focusable>
            </DialogSurface>
          </div>
        )}
      </div>
    </FocusContext.Provider>
  );
}
