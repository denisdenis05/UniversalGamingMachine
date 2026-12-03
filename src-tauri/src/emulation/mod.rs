pub mod catalog;
pub mod configuration;
mod controller_preparation;
pub mod detector;
pub mod discovery;
mod import;
mod jobs;
mod media;
mod optical;
pub mod readiness;
pub(crate) mod tool;
mod verification;

use discovery::{Game, Snapshot};
use notify::{RecursiveMode, Watcher};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
        Mutex, OnceLock, RwLock,
    },
    time::Duration,
};
use tauri::{Emitter, Manager};

const SCAN_INTERVAL_SECONDS: u64 = 10;
const FILE_SETTLE_MILLISECONDS: u64 = 600;
const MAXIMUM_PENDING_EVENTS: usize = 64;
const LAUNCH_ACKNOWLEDGEMENT_MILLISECONDS: u64 = 700;
const LIBRARY_CHANGED_EVENT: &str = "library-changed";
const LAUNCH_ERROR_EVENT: &str = "launch-error";
const MAIN_WINDOW: &str = "main";
static SNAPSHOT: OnceLock<RwLock<Snapshot>> = OnceLock::new();
static REFRESH: OnceLock<SyncSender<()>> = OnceLock::new();
static ACTION: Mutex<()> = Mutex::new(());
static STARTING: AtomicBool = AtomicBool::new(false);
static FORCE_REPROBE: AtomicBool = AtomicBool::new(false);

pub fn snapshot() -> Snapshot {
    SNAPSHOT
        .get_or_init(|| {
            RwLock::new(Snapshot {
                scanning: true,
                ..Snapshot::default()
            })
        })
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
}
pub fn refresh() {
    FORCE_REPROBE.store(true, Ordering::SeqCst);
    if let Some(sender) = REFRESH.get() {
        let _ = sender.try_send(());
    }
}
fn scan(scanner: &mut discovery::Scanner) -> Snapshot {
    match configuration::load() {
        Ok(configuration) => {
            let discs = if configuration.optical_discs {
                optical::list()
            } else {
                Ok(Vec::new())
            };
            scanner.scan(&configuration, discs)
        }
        Err(error) => Snapshot {
            diagnostics: vec![error],
            ..Snapshot::default()
        },
    }
}
pub fn scan_once() -> Snapshot {
    scan(&mut discovery::Scanner::default())
}
pub fn start(application: tauri::AppHandle) {
    let (sender, receiver) = mpsc::sync_channel(MAXIMUM_PENDING_EVENTS);
    if REFRESH.set(sender.clone()).is_err() {
        return;
    }
    std::thread::spawn(move || {
        let event_sender = sender.clone();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                if event.is_ok_and(|event| {
                    matches!(
                        event.kind,
                        notify::EventKind::Create(_)
                            | notify::EventKind::Modify(_)
                            | notify::EventKind::Remove(_)
                    )
                }) {
                    let _ = event_sender.try_send(());
                }
            })
            .ok();
        let mut watched: Vec<std::path::PathBuf> = Vec::new();
        let mut scanner = discovery::Scanner::default();
        loop {
            if let Ok(configuration) = configuration::load() {
                let mut roots = configuration.roots;
                if let Ok(path) = configuration::path() {
                    if let Some(directory) = path.parent() {
                        roots.push(directory.to_path_buf());
                    }
                }
                if roots != watched {
                    if let Some(watcher) = watcher.as_mut() {
                        for root in &watched {
                            let _ = watcher.unwatch(root);
                        }
                        for root in &roots {
                            let _ = watcher.watch(root, RecursiveMode::Recursive);
                        }
                    }
                    watched = roots;
                }
            }
            if FORCE_REPROBE.swap(false, Ordering::SeqCst) {
                scanner.clear_probes();
            }
            let next = scan(&mut scanner);
            let encoded = serde_json::to_string(&next).unwrap_or_default();
            let previous = snapshot();
            *SNAPSHOT
                .get()
                .unwrap()
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = next;
            if serde_json::to_string(&previous).unwrap_or_default() != encoded {
                let _ = application.emit(LIBRARY_CHANGED_EVENT, ());
            }
            let _ = receiver.recv_timeout(Duration::from_secs(SCAN_INTERVAL_SECONDS));
            std::thread::sleep(Duration::from_millis(FILE_SETTLE_MILLISECONDS));
            for _ in 0..MAXIMUM_PENDING_EVENTS {
                if receiver.try_recv().is_err() {
                    break;
                }
            }
        }
    });
}
fn focused(application: &tauri::AppHandle) -> Result<(), String> {
    if application
        .get_webview_window(MAIN_WINDOW)
        .and_then(|window| window.is_focused().ok())
        .unwrap_or(false)
    {
        Ok(())
    } else {
        Err("Return to the shell before changing media or launching".into())
    }
}
fn current(identifier: &str) -> Result<Game, String> {
    snapshot()
        .games
        .into_iter()
        .find(|game| game.id == identifier)
        .ok_or_else(|| "Media no longer exists; refresh your Library".into())
}
fn validate_file(game: &Game, configuration: &configuration::Configuration) -> Result<(), String> {
    let canonical = game
        .path
        .canonicalize()
        .map_err(|error| error.to_string())?;
    if !configuration
        .roots
        .iter()
        .filter_map(|root| root.canonicalize().ok())
        .any(|root| canonical.starts_with(root))
    {
        return Err("Media is outside the configured import folders".into());
    }
    if game.unsafe_manifest {
        return Err("Repair the unsafe or incomplete media manifest first".into());
    }
    let root = configuration
        .roots
        .iter()
        .filter_map(|root| root.canonicalize().ok())
        .find(|root| canonical.starts_with(root))
        .ok_or("Media root unavailable")?;
    let inspected = media::inspect(&canonical, &root)?;
    if !inspected.playlist_probes.is_empty() {
        let detection = detector::detect_media(&inspected, configuration)?;
        if detection.platform != game.platform && game.evidence != "User-confirmed platform" {
            return Err("Playlist platform changed; refresh the Library".into());
        }
    }
    let mut dependencies = vec![canonical];
    dependencies.extend(inspected.dependencies);
    if discovery::Fingerprint::read(&dependencies)? != game.fingerprint {
        refresh();
        return Err("Media changed since identification; wait for the Library to refresh".into());
    }
    Ok(())
}
#[tauri::command]
pub async fn emulation_readiness() -> Result<Vec<readiness::Report>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        configuration::load().map(|configuration| readiness::reports(&configuration))
    })
    .await
    .map_err(|error| error.to_string())?
}
#[tauri::command]
pub async fn emulation_import(id: String, application: tauri::AppHandle) -> Result<(), String> {
    focused(&application)?;
    tauri::async_runtime::spawn_blocking(move || {
        let game = current(&id)?;
        let disc = game.disc.ok_or("This entry is not a physical disc")?;
        let platform = game
            .platform
            .ok_or("Identify the physical disc before importing")?;
        let configuration = configuration::load()?;
        import::method(&disc, &platform)?;
        import::destination(&configuration)?;
        if !optical::list()?.iter().any(|current| current == &disc) {
            return Err("Disc is no longer available".into());
        }
        let job = jobs::shared().begin(&id, "disc import")?;
        std::thread::spawn(move || {
            let result = import::import(&disc, &platform, &configuration, &job);
            job.finish(result);
        });
        Ok(())
    })
    .await
    .map_err(|error| error.to_string())?
}
#[tauri::command]
pub fn emulation_job_status() -> jobs::Status {
    jobs::shared().status()
}
#[tauri::command]
pub fn emulation_job_cancel(application: tauri::AppHandle) -> Result<(), String> {
    focused(&application)?;
    jobs::shared().cancel();
    Ok(())
}
#[tauri::command]
pub async fn emulation_verify(id: String, application: tauri::AppHandle) -> Result<(), String> {
    focused(&application)?;
    tauri::async_runtime::spawn_blocking(move || {
        let game = current(&id)?;
        if game.optical {
            return Err("Import the disc before verifying its stored image".into());
        }
        validate_file(&game, &configuration::load()?)?;
        let job = jobs::shared().begin(&id, "verification")?;
        std::thread::spawn(move || {
            let result = verification::verify(&game, &job);
            job.finish(result);
        });
        Ok(())
    })
    .await
    .map_err(|error| error.to_string())?
}
#[tauri::command]
pub fn emulation_refresh() {
    refresh();
}
#[tauri::command]
pub fn emulation_platforms() -> Vec<catalog::Platform> {
    catalog::PLATFORMS.to_vec()
}
#[tauri::command]
pub async fn emulation_identify(
    id: String,
    platform: Option<String>,
    application: tauri::AppHandle,
) -> Result<(), String> {
    focused(&application)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _action = ACTION.lock().map_err(|_| "Media action unavailable")?;
        let game = current(&id)?;
        validate_file(&game, &configuration::load()?)?;
        discovery::save_override(&game, platform.as_deref())?;
        refresh();
        Ok(())
    })
    .await
    .map_err(|error| error.to_string())?
}
#[tauri::command]
pub async fn emulation_eject(id: String, application: tauri::AppHandle) -> Result<(), String> {
    focused(&application)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _action = ACTION.lock().map_err(|_| "Media action unavailable")?;
        let job = jobs::shared().status();
        if matches!(job.phase, jobs::Phase::Running) && job.entry == id {
            return Err("Cancel the media operation before ejecting".into());
        }
        let game = current(&id)?;
        let expected = game.disc.ok_or("This entry is not a physical disc")?;
        let disc = optical::list()?
            .into_iter()
            .find(|disc| disc == &expected)
            .ok_or("Disc has been removed")?;
        optical::eject(&disc)?;
        refresh();
        Ok(())
    })
    .await
    .map_err(|error| error.to_string())?
}
pub async fn launch(identifier: String, application: tauri::AppHandle) -> Result<(), String> {
    focused(&application)?;
    if STARTING.swap(true, Ordering::SeqCst) {
        return Err("An emulator is already starting".into());
    }
    struct StartingGuard;
    impl Drop for StartingGuard {
        fn drop(&mut self) {
            STARTING.store(false, Ordering::SeqCst);
        }
    }
    let guard = StartingGuard;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let game = current(&identifier)?;
        let configuration = configuration::load()?;
        if game.optical {
            let job = jobs::shared().status();
            if matches!(job.phase, jobs::Phase::Running) && job.entry == game.id {
                return Err(
                    "Wait for the disc import to finish or cancel it before playing".into(),
                );
            }
            let expected = game.disc.as_ref().ok_or("Missing optical drive")?;
            if !optical::list()?.iter().any(|disc| disc == expected) {
                return Err("Disc is no longer available".into());
            }
            let detected = detector::detect(&game.path, &configuration)?;
            if detected.platform != game.platform || detected.serial != game.serial {
                return Err("Disc changed; refresh the Library".into());
            }
        } else {
            validate_file(&game, &configuration)?;
        }
        if let Some(reason) = discovery::availability(&game, &configuration) {
            return Err(reason);
        }
        let platform = game
            .platform
            .as_deref()
            .and_then(catalog::platform)
            .ok_or("Choose the platform first")?;
        let engine = configuration.engine_for(platform, &game.id);
        let arguments = if game.optical {
            engine
                .disc_arguments
                .as_ref()
                .ok_or("Direct-disc launcher not configured")?
        } else {
            &engine.arguments
        };
        let content = game.path.to_str().ok_or("Media path is not valid UTF-8")?;
        let arguments = arguments
            .iter()
            .map(|argument| match argument.as_str() {
                catalog::CONTENT_PLACEHOLDER | catalog::DEVICE_PLACEHOLDER => content.to_string(),
                _ => argument.clone(),
            })
            .collect::<Vec<_>>();
        crate::sway::emulator_workspace()?;
        let program = engine.program_for(game.optical).to_string();
        let result = controller_preparation::command(&program, &arguments)
            .envs(&engine.environment)
            .current_dir(dirs::home_dir().unwrap_or_else(|| Path::new("/").into()))
            .stdin(std::process::Stdio::null())
            .spawn();
        let mut child = match result {
            Ok(child) => child,
            Err(error) => {
                crate::sway::home();
                return Err(format!("Cannot open {}: {error}", game.title));
            }
        };
        std::thread::sleep(Duration::from_millis(LAUNCH_ACKNOWLEDGEMENT_MILLISECONDS));
        match child.try_wait().map_err(|error| error.to_string())? {
            Some(status) if !status.success() => {
                crate::sway::home();
                Err(format!("{} exited with {status}", program))
            }
            Some(_) => Ok(()),
            None => {
                std::thread::spawn(move || match child.wait() {
                    Ok(status) if !status.success() => {
                        let _ = application.emit(
                            LAUNCH_ERROR_EVENT,
                            format!("{} exited with {status}", program),
                        );
                    }
                    Err(error) => {
                        log::warn!("Cannot reap emulator: {error}");
                    }
                    _ => {}
                });
                Ok(())
            }
        }
    })
    .await
    .map_err(|error| error.to_string())?
}
#[cfg(test)]
mod tests;
