//! Narrow adapters around NetworkManager and BlueZ; no shell, privilege escalation, or service changes.
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    sync::Mutex,
    time::{Duration, Instant},
};
static ACTION: Mutex<()> = Mutex::new(());

#[derive(Clone, Serialize)]
pub struct WifiNetwork {
    pub ssid: String,
    pub bssid: String,
    pub interface: String,
    pub signal: u8,
    pub security: String,
    pub connected: bool,
}
#[derive(Serialize)]
pub struct BluetoothDevice {
    pub address: String,
    pub name: String,
    pub paired: bool,
    pub connected: bool,
}
#[derive(Serialize)]
pub struct SettingsSnapshot {
    pub wifi: Vec<WifiNetwork>,
    pub wifi_enabled: bool,
    pub wifi_error: Option<String>,
    pub bluetooth: Vec<BluetoothDevice>,
    pub bluetooth_enabled: bool,
    pub bluetooth_error: Option<String>,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SettingsAction {
    WifiPower {
        enabled: bool,
    },
    WifiConnect {
        bssid: String,
        interface: String,
        password: String,
    },
    WifiDisconnect {
        interface: String,
    },
    BluetoothPower {
        enabled: bool,
    },
    BluetoothConnect {
        address: String,
        pair: bool,
    },
    BluetoothDisconnect {
        address: String,
    },
    Scan,
}

fn run(program: &str, args: &[&str], input: Option<&str>, seconds: u64) -> Result<String, String> {
    let mut child = Command::new(program).args(args).env("LC_ALL", "C").env("NO_COLOR", "1").env("TERM", "dumb")
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|e| format!("{program} unavailable: {e}. Install/configure the existing system service outside this app."))?;
    if let Some(value) = input {
        if let Some(mut pipe) = child.stdin.take() {
            let _ = pipe.write_all(value.as_bytes());
        }
    }
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let collect = |pipe: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = pipe.take(131072).read_to_end(&mut bytes);
            String::from_utf8_lossy(&bytes).into_owned()
        })
    };
    let out = collect(Box::new(stdout));
    let err = collect(Box::new(stderr));
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < Duration::from_secs(seconds) => {
                std::thread::sleep(Duration::from_millis(40))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "{program} did not finish. Check service availability and session permissions."
                ));
            }
        }
    };
    let output = out.join().unwrap_or_default();
    let errors = err.join().unwrap_or_default();
    // Never return subprocess output for secret-bearing actions, even on failure.
    if !status.success() {
        return Err(if input.is_some() {
            "Wi-Fi connection failed. Check the password and NetworkManager permissions.".into()
        } else {
            format!(
                "{program}: {}",
                errors.trim().chars().take(400).collect::<String>()
            )
        });
    }
    if output.contains("Failed to ")
        || output.contains("No default controller available")
        || output.contains("org.bluez.Error")
    {
        return Err(output
            .lines()
            .filter(|l| {
                l.contains("Failed") || l.contains("No default") || l.contains("org.bluez.Error")
            })
            .collect::<Vec<_>>()
            .join(" "));
    }
    Ok(output)
}
fn nm_timeout(args: &[&str], seconds: u64) -> Result<String, String> {
    let wait = seconds.saturating_sub(1).max(1).to_string();
    let mut argv = vec!["--colors", "no", "--wait", &wait];
    argv.extend_from_slice(args);
    run("nmcli", &argv, None, seconds)
}
fn nm(args: &[&str]) -> Result<String, String> {
    nm_timeout(args, 15)
}
fn bt(args: &[&str]) -> Result<String, String> {
    run("bluetoothctl", args, None, 16)
}
// nmcli escapes both the separator and backslashes in terse output.
fn fields(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut escaped = false;
    for c in line.chars() {
        if escaped {
            fields.last_mut().unwrap().push(c);
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == ':' {
            fields.push(String::new());
        } else {
            fields.last_mut().unwrap().push(c);
        }
    }
    if escaped {
        fields.last_mut().unwrap().push('\\');
    }
    fields
}
fn wifi_parse(text: &str) -> Vec<WifiNetwork> {
    text.lines()
        .filter_map(|line| {
            let f = fields(line);
            if f.len() != 7 || !address_valid(&f[1]) || f[0].is_empty() {
                return None;
            }
            Some(WifiNetwork {
                ssid: f[0].clone(),
                bssid: f[1].clone(),
                interface: f[2].clone(),
                signal: f[3].parse().unwrap_or(0),
                security: f[4].clone(),
                connected: f[5] == "yes" || f[6] == "*",
            })
        })
        .collect()
}
fn wifi_list(rescan: bool) -> Result<Vec<WifiNetwork>, String> {
    Ok(wifi_parse(&nm_timeout(
        &[
            "--terse",
            "--escape",
            "yes",
            "--fields",
            "SSID,BSSID,DEVICE,SIGNAL,SECURITY,ACTIVE,IN-USE",
            "device",
            "wifi",
            "list",
            "--rescan",
            if rescan { "yes" } else { "no" },
        ],
        if rescan { 15 } else { 4 },
    )?))
}
fn address_valid(value: &str) -> bool {
    let parts: Vec<_> = value.split(':').collect();
    parts.len() == 6
        && parts
            .iter()
            .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
}
fn property(info: &str, name: &str) -> bool {
    info.lines().any(|l| l.trim() == format!("{name}: yes"))
}
fn bluetooth_list() -> Result<(bool, Vec<BluetoothDevice>), String> {
    // A snapshot must remain bounded even with many stale/slow devices.
    let deadline = Instant::now() + Duration::from_secs(12);
    let read = |args: &[&str]| {
        let remaining = deadline.saturating_duration_since(Instant::now()).as_secs();
        if remaining == 0 {
            return Err("Bluetooth status timed out. Try scanning again.".into());
        }
        run("bluetoothctl", args, None, remaining.min(2))
    };
    let powered = property(&read(&["show"])?, "Powered");
    let listing = read(&["devices"])?;
    let mut devices = Vec::new();
    for line in listing.lines() {
        let Some(rest) = line.strip_prefix("Device ") else {
            continue;
        };
        let Some((address, name)) = rest.split_once(' ') else {
            continue;
        };
        if !address_valid(address) {
            continue;
        }
        if devices.len() >= 40 {
            break;
        }
        let info = read(&["info", address])?;
        devices.push(BluetoothDevice {
            address: address.into(),
            name: name.into(),
            paired: property(&info, "Paired"),
            connected: property(&info, "Connected"),
        });
    }
    devices.sort_by_key(|d| (!d.connected, !d.paired, d.name.clone()));
    Ok((powered, devices))
}
fn snapshot() -> SettingsSnapshot {
    // Independent services run concurrently. Missing NetworkManager cannot delay Bluetooth.
    std::thread::scope(|scope| {
        let wifi = scope.spawn(|| {
            let enabled = nm_timeout(&["radio", "wifi"], 3)
                .map(|s| s.trim() == "enabled")
                .unwrap_or(false);
            let (networks, error) = match wifi_list(false) {
                Ok(v) => (v, None),
                Err(e) => (Vec::new(), Some(e)),
            };
            (enabled, networks, error)
        });
        let bluetooth = bluetooth_list();
        let (wifi_enabled, wifi, wifi_error) = wifi.join().unwrap_or_else(|_| {
            (
                false,
                Vec::new(),
                Some("Wi-Fi status is unavailable".into()),
            )
        });
        let (bluetooth_enabled, bluetooth, bluetooth_error) = match bluetooth {
            Ok((p, v)) => (p, v, None),
            Err(e) => (false, Vec::new(), Some(e)),
        };
        SettingsSnapshot {
            wifi,
            wifi_enabled,
            wifi_error,
            bluetooth,
            bluetooth_enabled,
            bluetooth_error,
        }
    })
}
fn apply(action: SettingsAction) -> Result<(), String> {
    let _guard = ACTION
        .try_lock()
        .map_err(|_| "Another settings action is still running".to_string())?;
    match action {
        SettingsAction::WifiPower { enabled } => {
            nm(&["radio", "wifi", if enabled { "on" } else { "off" }])?;
        }
        SettingsAction::WifiDisconnect { interface } => {
            if !wifi_list(false)?
                .iter()
                .any(|n| n.interface == interface && n.connected)
            {
                return Err("This Wi-Fi interface is no longer connected".into());
            }
            nm(&["device", "disconnect", &interface])?;
        }
        SettingsAction::WifiConnect {
            bssid,
            interface,
            password,
        } => {
            if !address_valid(&bssid)
                || password.contains(['\n', '\r', '\0'])
                || password.len() > 128
            {
                return Err("Invalid Wi-Fi credentials".into());
            }
            let network = wifi_list(false)?
                .into_iter()
                .find(|n| n.bssid.eq_ignore_ascii_case(&bssid) && n.interface == interface)
                .ok_or("Network is no longer available. Scan again.")?;
            if network.security.contains("802.1X") || network.security.contains("WEP") {
                return Err(
                    "Enterprise and WEP networks require setup with a system network tool.".into(),
                );
            }
            let name = format!(
                "gaming-console-wifi-{}",
                bssid.replace(':', "").to_lowercase()
            );
            let existing = nm(&[
                "--get-values",
                "connection.uuid",
                "connection",
                "show",
                &name,
            ]);
            if existing.is_err() {
                let mut args = vec![
                    "connection",
                    "add",
                    "type",
                    "wifi",
                    "ifname",
                    &interface,
                    "con-name",
                    &name,
                    "ssid",
                    &network.ssid,
                ];
                let secured = network.security != "--" && !network.security.is_empty();
                if secured {
                    args.extend([
                        "wifi-sec.key-mgmt",
                        if network.security.contains("WPA3") && !network.security.contains("WPA2") {
                            "sae"
                        } else {
                            "wpa-psk"
                        },
                    ]);
                }
                nm(&args)?;
            }
            // Supply secrets over a pipe, never in argv, logs, a temporary file, or IPC responses.
            let secret = format!("802-11-wireless-security.psk:{password}\n");
            run(
                "nmcli",
                &[
                    "--colors",
                    "no",
                    "--wait",
                    "30",
                    "connection",
                    "up",
                    "id",
                    &name,
                    "ifname",
                    &interface,
                    "ap",
                    &bssid,
                    "passwd-file",
                    "/dev/stdin",
                ],
                Some(&secret),
                34,
            )?;
        }
        SettingsAction::BluetoothPower { enabled } => {
            bt(&["power", if enabled { "on" } else { "off" }])?;
        }
        SettingsAction::BluetoothDisconnect { address } => {
            if !address_valid(&address) {
                return Err("Invalid Bluetooth address".into());
            }
            bt(&["disconnect", &address])?;
        }
        SettingsAction::BluetoothConnect { address, pair } => {
            if !address_valid(&address) {
                return Err("Invalid Bluetooth address".into());
            }
            if pair {
                run(
                    "bluetoothctl",
                    &[
                        "--agent",
                        "NoInputNoOutput",
                        "--timeout",
                        "30",
                        "pair",
                        &address,
                    ],
                    None,
                    34,
                )?;
                bt(&["trust", &address])?;
            }
            run(
                "bluetoothctl",
                &["--timeout", "25", "connect", &address],
                None,
                29,
            )?;
        }
        SettingsAction::Scan => {
            // Each scan is bounded. An unavailable service must not prevent the other scan.
            let wifi = wifi_list(true);
            let bluetooth = run("bluetoothctl", &["--timeout", "8", "scan", "on"], None, 12);
            if let (Err(wifi), Err(bluetooth)) = (wifi, bluetooth) {
                return Err(format!("{wifi}\n{bluetooth}"));
            }
        }
    }
    Ok(())
}
#[tauri::command]
pub async fn settings_snapshot() -> Result<SettingsSnapshot, String> {
    tauri::async_runtime::spawn_blocking(snapshot)
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn settings_action(action: SettingsAction) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || apply(action))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nmcli_escaped_names_and_mac_addresses() {
        let networks = wifi_parse(r"Living\:Room\\TV:AA\:BB\:CC\:DD\:EE\:FF:wlan0:78:WPA2:yes:*");
        assert_eq!(networks.len(), 1);
        assert_eq!(networks[0].ssid, "Living:Room\\TV");
        assert_eq!(networks[0].bssid, "AA:BB:CC:DD:EE:FF");
        assert!(networks[0].connected);
    }
    #[test]
    fn malformed_records_and_addresses_are_rejected() {
        assert!(wifi_parse("bad:record").is_empty());
        for invalid in [
            "--help",
            "AA:BB:CC:DD:EE",
            "AA:BB:CC:DD:EE:GG",
            "AA:BB:CC:DD:EE:FF;reboot",
        ] {
            assert!(!address_valid(invalid));
        }
    }
    #[test]
    fn bluez_properties_require_exact_values() {
        assert!(property("\tConnected: yes\n", "Connected"));
        assert!(!property(
            "\tConnected: no\n\tServicesResolved: yes",
            "Connected"
        ));
    }
    #[test]
    fn typed_actions_reject_arbitrary_commands_and_extra_fields() {
        assert!(
            serde_json::from_str::<SettingsAction>(r#"{"kind":"execute","command":"reboot"}"#)
                .is_err()
        );
        assert!(serde_json::from_str::<SettingsAction>(
            r#"{"kind":"wifi_power","enabled":true,"command":"reboot"}"#
        )
        .is_err());
    }
}
