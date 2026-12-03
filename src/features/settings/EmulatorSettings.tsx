import { useEffect, useRef, useState } from "react";
import { Focusable } from "../../components/Focusable";
import { invoke } from "@tauri-apps/api/core";
import { native } from "../../backend";
import styles from "./Settings.module.css";

const REPORTS_PER_PAGE = 4;
interface EmulatorReport {
  platform: string;
  label: string;
  program: string;
  enabled: boolean;
  executable: boolean;
  missing_requirements: string[];
  version: string | null;
  version_error: string | null;
  experimental: boolean;
}
export function EmulatorSettings() {
  const [reports, setReports] = useState<EmulatorReport[]>([]);
  const [page, setPage] = useState(0);
  const [message, setMessage] = useState(
    "Check installed backends and configured firmware requirements.",
  );
  const [busy, setBusy] = useState(false);
  const mounted = useRef(true);
  const pending = useRef(false);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);
  const check = async () => {
    if (pending.current) return;
    if (!native) {
      setMessage("Backend checks require the native application.");
      return;
    }
    pending.current = true;
    setBusy(true);
    setMessage("Checking configured backends…");
    try {
      const next = await invoke<EmulatorReport[] | null>("emulation_readiness");
      if (mounted.current) {
        setReports(next ?? []);
        setPage(0);
        setMessage(
          "Availability does not certify game compatibility. Versions are checked only when configured.",
        );
      }
    } catch (error) {
      if (mounted.current) setMessage(String(error));
    } finally {
      pending.current = false;
      if (mounted.current) setBusy(false);
    }
  };
  const pages = Math.ceil(reports.length / REPORTS_PER_PAGE);
  return (
    <>
      <div className={styles.sectionTitle}>
        <h2>Emulators</h2>
        <Focusable
          id="emulators-check"
          className={styles.button}
          disabled={busy}
          onActivate={() => void check()}
        >
          {busy ? "Checking…" : "Check backends"}
        </Focusable>
      </div>
      <p className={styles.muted} role="status">
        {message}
      </p>
      <div className={styles.list} aria-label="Emulator readiness">
        {reports
          .slice(page * REPORTS_PER_PAGE, (page + 1) * REPORTS_PER_PAGE)
          .map((report) => (
            <div key={report.platform} className={styles.row}>
              <span>
                <strong>
                  {report.label}
                  {report.experimental ? " · Experimental" : ""}
                </strong>
                <small>
                  {report.program}
                  {report.version ? ` · ${report.version}` : ""}
                </small>
              </span>
              <span className={styles.state}>
                {!report.enabled
                  ? "Enable in emulators.toml"
                  : !report.executable
                    ? "Install backend"
                    : report.missing_requirements.length
                      ? "Required files missing"
                      : report.version_error
                        ? "Version check failed"
                        : "Backend found"}
              </span>
            </div>
          ))}
      </div>
      {pages > 1 && (
        <div className={styles.sectionTitle}>
          <Focusable
            id="emulators-previous"
            className={styles.button}
            disabled={page === 0}
            onActivate={() => setPage((previous) => previous - 1)}
          >
            Previous backends
          </Focusable>
          <span>
            {page + 1} / {pages}
          </span>
          <Focusable
            id="emulators-next"
            className={styles.button}
            disabled={page + 1 >= pages}
            onActivate={() => setPage((previous) => previous + 1)}
          >
            Next backends
          </Focusable>
        </div>
      )}
    </>
  );
}
