mod config;
mod console_actions;
mod controller;
mod emulation;
mod library;
mod lifecycle;
mod settings;
mod steam_close;
mod sway;
use config::Config;
use std::{
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
use tauri::{Emitter, Manager, State};

struct AppState {
    config: Result<Config, String>,
    launching: Arc<AtomicBool>,
    controllers: Arc<Mutex<controller::Status>>,
}
#[derive(serde::Serialize)]
struct PublicConfig {
    names: [String; 2],
    path: String,
    version: &'static str,
    sway: bool,
}
#[tauri::command]
fn configuration(state: State<AppState>) -> Result<PublicConfig, String> {
    let c = state.config.as_ref().map_err(Clone::clone)?;
    Ok(PublicConfig {
        names: c.steam.clone().map(|s| s.name),
        path: config::path()?.display().to_string(),
        version: env!("CARGO_PKG_VERSION"),
        sway: std::env::var_os("SWAYSOCK").is_some(),
    })
}
#[tauri::command]
fn controller_status(state: State<AppState>) -> controller::Status {
    state.controllers.lock().unwrap().clone()
}
// React acknowledges a committed screen before the hidden native window is shown.
#[tauri::command]
fn frontend_ready(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    }
    sd_notify::notify(&[sd_notify::NotifyState::Ready]).map_err(|e| e.to_string())?;
    log::info!("Frontend ready");
    Ok(())
}
struct LaunchGuard(Arc<AtomicBool>);
impl Drop for LaunchGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
#[tauri::command]
async fn launch(
    index: usize,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    if !app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false)
    {
        return Err("Return to the shell before launching".into());
    }
    let launcher = state
        .config
        .as_ref()
        .map_err(Clone::clone)?
        .launcher(index)?
        .clone();
    if state.launching.swap(true, Ordering::SeqCst) {
        return Err("A launcher is already starting".into());
    }
    let guard = LaunchGuard(state.launching.clone());
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        if let Some(matcher) = &launcher.window {
            if sway::restore(matcher)? {
                return Ok("Restored existing window".into());
            }
        }
        sway::workspace(index)?;
        log::info!("Starting configured launcher {}", index + 1);
        let mut child = Command::new(&launcher.program)
            .args(&launcher.args)
            .envs(&launcher.env)
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .current_dir(dirs::home_dir().unwrap_or_else(|| "/".into()))
            .spawn()
            .map_err(|e| {
                sway::home();
                format!("Could not start Steam {}: {e}", launcher.name)
            })?;
        std::thread::sleep(Duration::from_millis(700));
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(code) if !code.success() => {
                sway::home();
                return Err(format!(
                    "Steam {} launcher exited with {code}",
                    launcher.name
                ));
            }
            Some(_) => {}
            None => {
                std::thread::spawn(move || match child.wait() {
                    Ok(code) if !code.success() => {
                        log::warn!("Launcher exited: {code}");
                        let _ = app.emit(
                            "launch-error",
                            format!("Steam {} launcher exited with {code}", launcher.name),
                        );
                    }
                    Err(e) => log::error!("Could not reap launcher: {e}"),
                    _ => {}
                });
            }
        }
        Ok("Launcher started".into())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn force_close_steam(
    index: usize,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    if !app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false)
    {
        return Err("Return to the shell before closing Steam".into());
    }
    let launcher = state
        .config
        .as_ref()
        .map_err(Clone::clone)?
        .steam
        .get(index)
        .ok_or("Unknown launcher")?
        .clone();
    if state.launching.swap(true, Ordering::SeqCst) {
        return Err("A launcher action is already running".into());
    }
    let guard = LaunchGuard(state.launching.clone());
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let result = steam_close::run(&launcher)?;
        sway::home();
        Ok(result)
    })
    .await
    .map_err(|e| e.to_string())?
}
fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    // Headless diagnostic path uses the same production config validation, no graphical runtime.
    if std::env::args().any(|argument| argument == "--check-emulators") {
        match emulation::configuration::load() {
            Ok(configuration) => println!(
                "{}",
                serde_json::to_string_pretty(&emulation::readiness::reports(&configuration))
                    .unwrap()
            ),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    if std::env::args().any(|a| a == "--check-config") {
        match Config::load() {
            Ok(c) => {
                println!(
                    "Configuration valid: Steam {}, Steam {}",
                    c.steam[0].name, c.steam[1].name
                );
                return;
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        }
    }
    if std::env::args().any(|argument| argument == "--list-emulators") {
        println!(
            "{}",
            serde_json::to_string_pretty(emulation::catalog::PLATFORMS)
                .expect("Emulator catalogue serialization")
        );
        return;
    }
    if std::env::args().any(|argument| argument == "--scan-library") {
        println!(
            "{}",
            serde_json::to_string_pretty(&emulation::scan_once())
                .expect("Media snapshot serialization")
        );
        return;
    }
    // Avoid first-frame DMA-BUF import failures on multi-GPU Wayland setups.
    // Shared-memory transport keeps WebKit rendering enabled and does not affect Steam.
    if std::env::var_os("WAYLAND_DISPLAY").is_some()
        && std::env::var_os("WEBKIT_DMABUF_RENDERER_FORCE_SHM").is_none()
    {
        std::env::set_var("WEBKIT_DMABUF_RENDERER_FORCE_SHM", "1");
    }
    let focused = Arc::new(AtomicBool::new(false));
    let controller_state = Arc::new(Mutex::new(controller::Status::default()));
    let focus_setup = focused.clone();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }
        }))
        .manage(AppState {
            config: Config::load(),
            launching: Arc::new(AtomicBool::new(false)),
            controllers: controller_state.clone(),
        })
        .on_page_load(|_, payload| {
            log::info!("Frontend page load: {:?}", payload.event());
        })
        .setup(move |app| {
            log::info!("Gaming Console {} starting", env!("CARGO_PKG_VERSION"));
            if let Some(window) = app.get_webview_window("main") {
                if std::env::args().any(|a| a == "--windowed") {
                    window.set_fullscreen(false)?;
                    window.set_decorations(true)?;
                    window.set_size(tauri::LogicalSize::new(1280.0, 720.0))?;
                }
                focus_setup.store(window.is_focused().unwrap_or(false), Ordering::Relaxed);
            }
            lifecycle::start();
            emulation::start(app.handle().clone());
            controller::start(app.handle().clone(), focus_setup, controller_state);
            Ok(())
        })
        .on_window_event(move |_, event| {
            if let tauri::WindowEvent::Focused(value) = event {
                focused.store(*value, Ordering::Relaxed);
            }
        })
        .invoke_handler(tauri::generate_handler![
            console_actions::receiver_status,
            console_actions::receiver_set_enabled,
            console_actions::suspend_machine,
            console_actions::reboot_machine,
            frontend_ready,
            configuration,
            controller_status,
            launch,
            force_close_steam,
            emulation::emulation_refresh,
            emulation::emulation_platforms,
            emulation::emulation_identify,
            emulation::emulation_eject,
            emulation::emulation_verify,
            emulation::emulation_import,
            emulation::emulation_readiness,
            emulation::emulation_job_status,
            emulation::emulation_job_cancel,
            library::library_list,
            library::library_launch,
            settings::settings_snapshot,
            settings::settings_action
        ])
        .run(tauri::generate_context!())
        .expect("Gaming Console could not start; inspect session journal");
}
