import { useCallback, useEffect, useRef, useState } from "react";
import { setFocus } from "@noriginmedia/norigin-spatial-navigation";
import { Focusable } from "../../components/Focusable";
import type { Configuration, ControllerStatus } from "../../backend";
import {
  changeSettings,
  readSettings,
  type SettingsAction,
  type SettingsSnapshot,
  type WifiNetwork,
} from "./api";
import { EmulatorSettings } from "./EmulatorSettings";
import { PasswordKeyboard } from "./PasswordKeyboard";
import { PowerButton } from "../console-actions/PowerButton";
import styles from "./Settings.module.css";
export function SettingsPage({
  config,
  controllers,
}: {
  config: Configuration;
  controllers: ControllerStatus;
}) {
  const [section, setSection] = useState<
    "wifi" | "bluetooth" | "emulators" | "about"
  >("wifi");
  const [data, setData] = useState<SettingsSnapshot | null>(null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  const [network, setNetwork] = useState<WifiNetwork | null>(null);
  const mounted = useRef(true);
  const pending = useRef(false);
  const refresh = useCallback(async () => {
    const next = await readSettings();
    if (mounted.current) setData(next);
  }, []);
  useEffect(() => {
    mounted.current = true;
    void refresh().catch((e) => {
      if (mounted.current) setMessage(String(e));
    });
    return () => {
      mounted.current = false;
    };
  }, [refresh]);
  const run = useCallback(
    async (action: SettingsAction) => {
      if (pending.current) return;
      pending.current = true;
      setBusy(true);
      setMessage("");
      try {
        await changeSettings(action);
        if (mounted.current)
          setMessage(
            action.kind === "scan"
              ? "Scan complete."
              : "Connection settings updated.",
          );
      } catch (e) {
        if (mounted.current)
          setMessage(e instanceof Error ? e.message : String(e));
      } finally {
        try {
          await refresh();
        } catch (e) {
          if (mounted.current) setMessage(String(e));
        }
        pending.current = false;
        if (mounted.current) setBusy(false);
      }
    },
    [refresh],
  );
  const back = useCallback(() => {
    setNetwork(null);
    setFocus("settings-wifi");
  }, []);
  const connect = (item: WifiNetwork) => {
    if (item.connected) {
      void run({ kind: "wifi_disconnect", interface: item.interface });
      return;
    }
    if (item.security && item.security !== "--") {
      setNetwork(item);
      return;
    }
    void run({
      kind: "wifi_connect",
      bssid: item.bssid,
      interface: item.interface,
      password: "",
    });
  };
  return (
    <section className={styles.settingsPage} aria-label="Connection settings">
      <div className={styles.heading}>
        <div>
          <span className={styles.eyebrow}>MAKE YOURSELF AT HOME</span>
          <h1>Settings</h1>
        </div>
        <PowerButton
          id="settings-sleep"
          className={styles.button}
          onError={setMessage}
        />
        <PowerButton
          id="settings-restart"
          action="reboot"
          className={styles.button}
          onError={setMessage}
        />
        <Focusable
          id="settings-refresh"
          className={styles.button}
          disabled={busy}
          onActivate={() => void run({ kind: "scan" })}
        >
          {busy ? "Working…" : "Scan devices"}
        </Focusable>
      </div>
      <div className={styles.layout}>
        <nav className={styles.sections} aria-label="Settings categories">
          {(
            [
              ["wifi", "Wi-Fi"],
              ["bluetooth", "Bluetooth"],
              ["emulators", "Emulators"],
              ["about", "About"],
            ] as const
          ).map(([id, label]) => (
            <Focusable
              key={id}
              id={`settings-${id}`}
              className={`${styles.category} ${section === id ? styles.selected : ""}`}
              onActivate={() => setSection(id)}
            >
              {label}
            </Focusable>
          ))}
        </nav>
        <div className={styles.content}>
          {!data && (
            <p className={styles.muted}>
              Checking available connection services…
            </p>
          )}
          {section === "wifi" && data && (
            <>
              <div className={styles.sectionTitle}>
                <h2>Wi-Fi</h2>
                {!data.wifi_error && (
                  <Focusable
                    id="wifi-toggle"
                    disabled={busy}
                    className={styles.button}
                    onActivate={() =>
                      void run({
                        kind: "wifi_power",
                        enabled: !data.wifi_enabled,
                      })
                    }
                  >
                    Turn {data.wifi_enabled ? "off" : "on"}
                  </Focusable>
                )}
              </div>
              {data.wifi_error ? (
                <p className={styles.notice}>
                  {data.wifi_error}
                  <br />
                  This app uses NetworkManager. It does not replace your current
                  Ethernet or network configuration.
                </p>
              ) : (
                <>
                  <p className={styles.muted}>
                    {data.wifi_enabled
                      ? "Choose a network to connect. Select a connected network to disconnect."
                      : "Wi-Fi is off. Turn it on to connect."}
                  </p>
                  <div className={styles.list} aria-label="Wi-Fi networks">
                    {data.wifi.map((item, index) => (
                      <Focusable
                        key={`${item.bssid}-${item.interface}`}
                        id={`wifi-network-${index}`}
                        disabled={busy}
                        className={styles.row}
                        onActivate={() => connect(item)}
                      >
                        <span>
                          <strong>{item.ssid}</strong>
                          <small>
                            {item.security && item.security !== "--"
                              ? item.security
                              : "Open network"}{" "}
                            · {item.signal}% signal
                          </small>
                        </span>
                        <span className={styles.state}>
                          {item.connected
                            ? "Connected / Disconnect"
                            : "Connect"}
                        </span>
                      </Focusable>
                    ))}
                    {data.wifi.length === 0 && (
                      <p className={styles.muted}>
                        No networks found. Turn Wi-Fi on and choose Scan
                        devices.
                      </p>
                    )}
                  </div>
                </>
              )}
            </>
          )}
          {section === "bluetooth" && data && (
            <>
              <div className={styles.sectionTitle}>
                <h2>Bluetooth</h2>
                {!data.bluetooth_error && (
                  <Focusable
                    id="bluetooth-toggle"
                    disabled={busy}
                    className={styles.button}
                    onActivate={() =>
                      void run({
                        kind: "bluetooth_power",
                        enabled: !data.bluetooth_enabled,
                      })
                    }
                  >
                    Turn {data.bluetooth_enabled ? "off" : "on"}
                  </Focusable>
                )}
              </div>
              {data.bluetooth_error ? (
                <p className={styles.notice}>{data.bluetooth_error}</p>
              ) : (
                <>
                  <p className={styles.muted}>
                    Put your device in pairing mode, then choose Scan devices.
                    For DualSense, hold Create + PS until the light flashes.
                  </p>
                  <div className={styles.list} aria-label="Bluetooth devices">
                    {data.bluetooth.map((item, index) => (
                      <Focusable
                        key={item.address}
                        id={`bluetooth-device-${index}`}
                        disabled={busy}
                        className={styles.row}
                        onActivate={() =>
                          void run(
                            item.connected
                              ? {
                                  kind: "bluetooth_disconnect",
                                  address: item.address,
                                }
                              : {
                                  kind: "bluetooth_connect",
                                  address: item.address,
                                  pair: !item.paired,
                                },
                          )
                        }
                      >
                        <span>
                          <strong>{item.name}</strong>
                          <small>
                            {item.address} ·{" "}
                            {item.paired ? "Paired" : "Not paired"}
                          </small>
                        </span>
                        <span className={styles.state}>
                          {item.connected
                            ? "Disconnect"
                            : item.paired
                              ? "Connect"
                              : "Pair & connect"}
                        </span>
                      </Focusable>
                    ))}
                    {data.bluetooth.length === 0 && (
                      <p className={styles.muted}>
                        No devices found. Turn Bluetooth on and choose Scan
                        devices.
                      </p>
                    )}
                  </div>
                  <p className={styles.fine}>
                    Devices requiring a PIN or numeric confirmation need a
                    system Bluetooth agent. Disconnecting your only controller
                    requires a keyboard or another controller to reconnect.
                  </p>
                </>
              )}
            </>
          )}
          {section === "emulators" && <EmulatorSettings />}
          {section === "about" && (
            <>
              <h2>Your console</h2>
              <dl className={styles.about}>
                <div>
                  <dt>Steam environments</dt>
                  <dd>
                    Steam {config.names[0]} / Steam {config.names[1]}
                  </dd>
                </div>
                <div>
                  <dt>Controllers</dt>
                  <dd>
                    {controllers.error ||
                      controllers.names.join(", ") ||
                      "Waiting for a controller"}
                  </dd>
                </div>
                <div>
                  <dt>Navigation</dt>
                  <dd>D-pad or left stick · L1 / R1 tabs</dd>
                </div>
                <div>
                  <dt>Session</dt>
                  <dd>
                    {config.sway
                      ? "Sway gaming session"
                      : "Desktop / development"}
                  </dd>
                </div>
                <div>
                  <dt>Version</dt>
                  <dd>{config.version}</dd>
                </div>
              </dl>
            </>
          )}
          <p className={styles.message} role="status" aria-live="polite">
            {busy
              ? "Applying settings. This can take up to 45 seconds…"
              : message}
          </p>
        </div>
      </div>
      {network && (
        <PasswordKeyboard
          name={network.ssid}
          onBack={back}
          onConnect={(password) => {
            setNetwork(null);
            setFocus("settings-wifi");
            void run({
              kind: "wifi_connect",
              bssid: network.bssid,
              interface: network.interface,
              password,
            });
          }}
        />
      )}
    </section>
  );
}
