use serde::Serialize;
use std::{fs, os::unix::fs::PermissionsExt, sync::Mutex, time::Duration};
use tauri::Manager;

const RECEIVER_UNIT: &str = "gaming-console-receiver.service";
const RECEIVER_ALIAS: &str = "Gaming Console";
const RECEIVER_DATA_DIRECTORY: &str = "gaming-console/localsend";
const LOCALSEND_PREFERENCES: &str = "org.localsend.localsend_app/shared_preferences.json";
const INCOMING_DIRECTORY: &str = "Games/Incoming";
const LOGIN_SERVICE: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const LOGIN_MANAGER: &str = "org.freedesktop.login1.Manager";
const ACTION_TIMEOUT_SECONDS: u64 = 10;
static RECEIVER_ACTION: Mutex<()> = Mutex::new(());
static POWER_ACTION: Mutex<()> = Mutex::new(());

fn receiver_command(arguments: &[&str]) -> Result<String, String> {
    crate::emulation::tool::output(
        "systemctl",
        &arguments
            .iter()
            .map(|argument| (*argument).to_string())
            .collect::<Vec<_>>(),
        Duration::from_secs(ACTION_TIMEOUT_SECONDS),
    )
}
#[derive(Serialize)]
pub struct ReceiverStatus {
    running: bool,
    destination: String,
    alias: &'static str,
}
fn require_focus(app: &tauri::AppHandle) -> Result<(), String> {
    if app
        .get_webview_window("main")
        .and_then(|window| window.is_focused().ok())
        .unwrap_or(false)
    {
        Ok(())
    } else {
        Err("Return to the console before using this action".into())
    }
}
fn preferences(
    existing: serde_json::Value,
    destination: &std::path::Path,
) -> Result<serde_json::Value, String> {
    let mut values = existing
        .as_object()
        .cloned()
        .ok_or("LocalSend settings must be a JSON object")?;
    values.insert(
        "flutter.ls_destination".into(),
        serde_json::json!(destination),
    );
    values.insert("flutter.ls_alias".into(), serde_json::json!(RECEIVER_ALIAS));
    values.insert("flutter.ls_quick_save".into(), serde_json::json!("on"));
    values.insert(
        "flutter.ls_minimize_to_tray".into(),
        serde_json::json!(false),
    );
    Ok(serde_json::Value::Object(values))
}
fn destination() -> Result<std::path::PathBuf, String> {
    let home = dirs::home_dir().ok_or("Home directory unavailable")?;
    let games = home.join("Games");
    fs::create_dir_all(&games).map_err(|error| error.to_string())?;
    let canonical_games = games.canonicalize().map_err(|error| error.to_string())?;
    let configuration = crate::emulation::configuration::load()?;
    if !configuration.roots.iter().any(|root| {
        root.canonicalize()
            .ok()
            .is_some_and(|root| canonical_games.starts_with(root))
    }) {
        return Err("Add your Games folder to emulators.toml roots before receiving games".into());
    }
    let incoming = home.join(INCOMING_DIRECTORY);
    fs::create_dir_all(&incoming).map_err(|error| error.to_string())?;
    let canonical_incoming = incoming.canonicalize().map_err(|error| error.to_string())?;
    if !canonical_incoming.starts_with(&canonical_games) {
        return Err("Incoming folder must remain inside Games".into());
    }
    Ok(canonical_incoming)
}
#[tauri::command]
pub async fn receiver_status() -> Result<ReceiverStatus, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let active = receiver_command(&[
            "--user",
            "show",
            "--property=ActiveState",
            "--value",
            RECEIVER_UNIT,
        ])?;
        Ok(ReceiverStatus {
            running: active.trim() == "active",
            destination: dirs::home_dir()
                .ok_or("Home unavailable")?
                .join(INCOMING_DIRECTORY)
                .display()
                .to_string(),
            alias: RECEIVER_ALIAS,
        })
    })
    .await
    .map_err(|error| error.to_string())?
}
#[tauri::command]
pub async fn receiver_set_enabled(enabled: bool, app: tauri::AppHandle) -> Result<(), String> {
    require_focus(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = RECEIVER_ACTION
            .try_lock()
            .map_err(|_| "A receiver action is already running")?;
        if !enabled {
            receiver_command(&["--user", "stop", RECEIVER_UNIT])?;
            return Ok(());
        }
        let active = receiver_command(&[
            "--user",
            "show",
            "--property=ActiveState",
            "--value",
            RECEIVER_UNIT,
        ])?;
        if active.trim() == "active" {
            return Ok(());
        }
        let destination = destination()?;
        let receiver_data_directory = dirs::data_local_dir()
            .ok_or("Data directory unavailable")?
            .join(RECEIVER_DATA_DIRECTORY);
        let preferences_path = receiver_data_directory.join(LOCALSEND_PREFERENCES);
        fs::create_dir_all(
            preferences_path
                .parent()
                .ok_or("Preferences path unavailable")?,
        )
        .map_err(|error| error.to_string())?;
        let existing = match fs::read(&preferences_path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| error.to_string())?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => serde_json::json!({}),
            Err(error) => return Err(error.to_string()),
        };
        let mut temporary = tempfile::NamedTempFile::new_in(preferences_path.parent().unwrap())
            .map_err(|error| error.to_string())?;
        use std::io::Write;
        temporary
            .write_all(
                &serde_json::to_vec_pretty(&preferences(existing, &destination)?)
                    .map_err(|error| error.to_string())?,
            )
            .map_err(|error| error.to_string())?;
        temporary
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|error| error.to_string())?;
        temporary
            .persist(preferences_path)
            .map_err(|error| error.to_string())?;
        receiver_command(&["--user", "start", RECEIVER_UNIT])?;
        Ok(())
    })
    .await
    .map_err(|error| error.to_string())?
}
#[derive(Clone, Copy)]
enum PowerAction {
    Suspend,
    Reboot,
}
impl PowerAction {
    fn method(self) -> &'static str {
        match self {
            Self::Suspend => "Suspend",
            Self::Reboot => "Reboot",
        }
    }
    fn capability_method(self) -> &'static str {
        match self {
            Self::Suspend => "CanSuspend",
            Self::Reboot => "CanReboot",
        }
    }
}
fn request_power_action(
    action: PowerAction,
    capability: impl FnOnce(&str) -> Result<String, String>,
    request: impl FnOnce(&str) -> Result<(), String>,
) -> Result<(), String> {
    let availability = capability(action.capability_method())?;
    if availability != "yes" {
        return Err(format!(
            "{} unavailable without additional authorization ({availability})",
            action.method()
        ));
    }
    request(action.method()).map_err(|error| format!("Could not {}: {error}", action.method()))
}
async fn power_action(app: tauri::AppHandle, action: PowerAction) -> Result<(), String> {
    require_focus(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = POWER_ACTION
            .try_lock()
            .map_err(|_| "A power request is already running")?;
        let connection = zbus::blocking::Connection::system().map_err(|error| error.to_string())?;
        let manager =
            zbus::blocking::Proxy::new(&connection, LOGIN_SERVICE, LOGIN_PATH, LOGIN_MANAGER)
                .map_err(|error| error.to_string())?;
        request_power_action(
            action,
            |method| manager.call(method, &()).map_err(|error| error.to_string()),
            |method| {
                manager
                    .call::<_, _, ()>(method, &(false,))
                    .map_err(|error| error.to_string())
            },
        )
    })
    .await
    .map_err(|error| error.to_string())?
}
#[tauri::command]
pub async fn suspend_machine(app: tauri::AppHandle) -> Result<(), String> {
    power_action(app, PowerAction::Suspend).await
}
#[tauri::command]
pub async fn reboot_machine(app: tauri::AppHandle) -> Result<(), String> {
    power_action(app, PowerAction::Reboot).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn power_actions_request_the_correct_logind_operation() {
        for (action, capability_method, request_method) in [
            (PowerAction::Suspend, "CanSuspend", "Suspend"),
            (PowerAction::Reboot, "CanReboot", "Reboot"),
        ] {
            request_power_action(
                action,
                |method| {
                    assert_eq!(method, capability_method);
                    Ok("yes".into())
                },
                |method| {
                    assert_eq!(method, request_method);
                    Ok(())
                },
            )
            .unwrap();
        }
    }
    #[test]
    fn reboot_does_not_request_authentication_or_bypass_denial() {
        for availability in ["no", "challenge", "na"] {
            let result = request_power_action(
                PowerAction::Reboot,
                |_| Ok(availability.into()),
                |_| panic!("Denied reboot must not be requested"),
            );
            assert!(result.unwrap_err().contains(availability));
        }
        assert_eq!(
            request_power_action(
                PowerAction::Reboot,
                |_| Err("Service unavailable".into()),
                |_| panic!("Unavailable logind must not be called")
            ),
            Err("Service unavailable".into())
        );
        assert!(request_power_action(
            PowerAction::Reboot,
            |_| Ok("yes".into()),
            |_| Err("Inhibited".into())
        )
        .unwrap_err()
        .contains("Inhibited"));
    }
    #[test]
    fn receiving_preserves_tls_identity_and_sets_destination_without_changing_user_profile() {
        let identity = "fixture-certificate";
        let destination = std::path::Path::new("/home/player/Games/Incoming");
        let result = preferences(
            serde_json::json!({"flutter.ls_security_context": identity, "other": true}),
            destination,
        )
        .unwrap();
        assert_eq!(result["flutter.ls_security_context"], identity);
        assert_eq!(
            result["flutter.ls_destination"],
            destination.to_str().unwrap()
        );
        assert_eq!(result["flutter.ls_quick_save"], "on");
        assert_eq!(result["other"], true);
        assert!(preferences(serde_json::json!([]), destination).is_err());
    }
}
