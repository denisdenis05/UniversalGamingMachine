use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
};
use tauri::Manager;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Steam1,
    Steam2,
    Local,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: String,
    title: String,
    #[serde(default = "local_source")]
    source: Source,
    program: String,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    env: BTreeMap<String, String>,
    requires: Option<PathBuf>,
}
fn local_source() -> Source {
    Source::Local
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Library {
    #[serde(default)]
    entries: Vec<Entry>,
}
#[derive(Serialize)]
pub struct PublicEntry {
    id: String,
    title: String,
    source: Source,
    available: bool,
    unavailable_reason: Option<String>,
    platform: Option<String>,
    platform_label: Option<String>,
    engine: Option<String>,
    optical: bool,
    evidence: Option<String>,
    experimental: bool,
}
#[derive(Serialize)]
pub struct Snapshot {
    entries: Vec<PublicEntry>,
    path: String,
    diagnostics: Vec<String>,
    scanning: bool,
    emulator_configuration_path: String,
}
fn path() -> Result<PathBuf, String> {
    let root = dirs::config_dir().ok_or("No XDG configuration directory available")?;
    if !root.is_absolute() {
        return Err("XDG_CONFIG_HOME must be absolute".into());
    }
    Ok(root.join("gaming-console/library.toml"))
}
fn parse(text: &str) -> Result<Library, String> {
    let library: Library = toml::from_str(text).map_err(|e| format!("Invalid library: {e}"))?;
    if library.entries.len() > 500 {
        return Err("Library supports up to 500 curated entries".into());
    }
    let mut ids = HashSet::new();
    for entry in &library.entries {
        if entry.id.starts_with("media-")
            || entry.id.is_empty()
            || entry.id.len() > 80
            || !entry
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            || !ids.insert(&entry.id)
        {
            return Err(
                "Library IDs must be unique and contain only letters, numbers, - or _".into(),
            );
        }
        if entry.title.trim().is_empty()
            || entry.title.chars().count() > 120
            || entry.title.chars().any(char::is_control)
        {
            return Err("Library titles must contain 1–120 readable characters".into());
        }
        if entry.program.trim().is_empty()
            || entry.program.contains('\0')
            || entry.args.iter().any(|a| a.contains('\0'))
        {
            return Err("Library launcher contains an invalid program or argument".into());
        }
        if entry.requires.as_ref().is_some_and(|p| !p.is_absolute()) {
            return Err("Library requires paths must be absolute".into());
        }
        if entry
            .env
            .iter()
            .any(|(k, v)| k.is_empty() || k.contains(['=', '\0']) || v.contains('\0'))
        {
            return Err("Invalid library environment variable".into());
        }
    }
    Ok(library)
}
fn load() -> Result<Library, String> {
    let file = path()?;
    match std::fs::read_to_string(&file) {
        Ok(text) => parse(&text).map_err(|e| format!("{}: {e}", file.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Library::default()),
        Err(e) => Err(format!("Cannot read {}: {e}", file.display())),
    }
}
fn executable_exists(program: &str, configured_path: Option<&String>) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let executable = |p: &Path| {
        p.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    if program.contains('/') {
        return Path::new(program).is_absolute() && executable(Path::new(program));
    }
    configured_path
        .map(std::ffi::OsString::from)
        .or_else(|| std::env::var_os("PATH"))
        .is_some_and(|paths| std::env::split_paths(&paths).any(|p| executable(&p.join(program))))
}
fn unavailable(entry: &Entry) -> Option<String> {
    if entry.requires.as_ref().is_some_and(|p| !p.exists()) {
        return Some("Required file or media is unavailable".into());
    }
    if !executable_exists(&entry.program, entry.env.get("PATH")) {
        return Some("Launcher is not installed or executable".into());
    }
    None
}
#[tauri::command]
pub fn library_list() -> Result<Snapshot, String> {
    let discovered = crate::emulation::snapshot();
    let mut entries: Vec<PublicEntry> = load()?
        .entries
        .into_iter()
        .map(|entry| {
            let reason = unavailable(&entry);
            PublicEntry {
                id: entry.id,
                title: entry.title,
                source: entry.source,
                available: reason.is_none(),
                unavailable_reason: reason,
                platform: None,
                platform_label: None,
                engine: None,
                optical: false,
                evidence: None,
                experimental: false,
            }
        })
        .collect();
    entries.extend(discovered.games.into_iter().map(|game| PublicEntry {
        id: game.id,
        title: game.title,
        source: Source::Local,
        available: game.available,
        unavailable_reason: game.unavailable_reason,
        platform: game.platform,
        platform_label: Some(game.platform_label),
        engine: game.engine,
        optical: game.optical,
        evidence: Some(game.evidence),
        experimental: game.experimental,
    }));
    Ok(Snapshot {
        entries,
        path: path()?.display().to_string(),
        diagnostics: discovered.diagnostics,
        scanning: discovered.scanning,
        emulator_configuration_path: discovered.configuration_path,
    })
}
static LAUNCHING: AtomicBool = AtomicBool::new(false);
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        LAUNCHING.store(false, Ordering::SeqCst);
    }
}
#[tauri::command]
pub async fn library_launch(id: String, app: tauri::AppHandle) -> Result<(), String> {
    if id.starts_with("media-") {
        return crate::emulation::launch(id, app).await;
    }
    if !app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false)
    {
        return Err("Return to the shell before launching".into());
    }
    if LAUNCHING.swap(true, Ordering::SeqCst) {
        return Err("A library launcher is already starting".into());
    }
    let guard = Guard;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let entry = load()?
            .entries
            .into_iter()
            .find(|e| e.id == id)
            .ok_or("This entry no longer exists. Refresh the Library")?;
        if let Some(reason) = unavailable(&entry) {
            return Err(reason);
        }
        let mut child = Command::new(&entry.program)
            .args(&entry.args)
            .envs(&entry.env)
            .current_dir(dirs::home_dir().unwrap_or_else(|| "/".into()))
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("Could not open {}: {e}", entry.title))?;
        std::thread::sleep(std::time::Duration::from_millis(700));
        if let Some(code) = child.try_wait().map_err(|e| e.to_string())? {
            if !code.success() {
                return Err(format!("{} launcher exited with {code}", entry.title));
            }
        } else {
            std::thread::spawn(move || {
                if let Err(e) = child.wait() {
                    log::warn!("Could not reap library launcher: {e}");
                }
            });
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_is_real_empty_library() {
        assert!(parse("").unwrap().entries.is_empty());
    }
    #[test]
    fn curated_launcher_preserves_literal_arguments() {
        let l = parse("[[entries]]\nid='my-game'\ntitle='My game'\nprogram='/bin/true'\nargs=['$(touch nope)', '--flag']\nsource='steam2'\n").unwrap();
        assert_eq!(l.entries[0].args[0], "$(touch nope)");
        assert!(unavailable(&l.entries[0]).is_none());
    }
    #[test]
    fn invalid_or_duplicate_entries_are_rejected() {
        let entry = "[[entries]]\nid='game'\ntitle='Game'\nprogram='/bin/true'\n";
        assert!(parse(&format!("{entry}{entry}")).is_err());
        assert!(parse(&entry.replace("id='game'", "id='../game'")).is_err());
        assert!(parse(&format!("{entry}requires='relative.iso'\n")).is_err());
    }
    #[test]
    fn missing_required_media_disables_entry() {
        let l = parse("[[entries]]\nid='disc'\ntitle='Disc'\nprogram='/bin/true'\nrequires='/nonexistent-console-test-disc.iso'\n").unwrap();
        assert_eq!(
            unavailable(&l.entries[0]).as_deref(),
            Some("Required file or media is unavailable")
        );
    }
}
