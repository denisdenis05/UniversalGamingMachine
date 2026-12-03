use super::{
    catalog,
    configuration::{self, Configuration},
    detector::{self, Detection},
    media, optical,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

const STABILITY_SECONDS: u64 = 2;
const OVERRIDES_NAME: &str = "gaming-console/media-overrides.json";
const MAXIMUM_OVERRIDES_BYTES: u64 = 1_048_576;
const MAXIMUM_DIAGNOSTICS: usize = 6;
const SCAN_BUDGET_SECONDS: u64 = 12;
const FAILED_PROBE_RETRY_SECONDS: u64 = 60;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Fingerprint {
    files: Vec<(PathBuf, u64, u128)>,
}
impl Fingerprint {
    pub fn paths(&self) -> Vec<PathBuf> {
        self.files.iter().map(|(path, _, _)| path.clone()).collect()
    }
    pub fn read(paths: &[PathBuf]) -> Result<Self, String> {
        let mut files = Vec::new();
        for path in paths {
            let metadata = std::fs::metadata(path).map_err(|error| error.to_string())?;
            if !metadata.is_file() && !metadata.is_dir() {
                return Err("Media dependency is not a regular file or supported folder".into());
            }
            let modified = metadata.modified().map_err(|error| error.to_string())?;
            if modified.elapsed().unwrap_or_default() < Duration::from_secs(STABILITY_SECONDS) {
                return Err("Waiting for the file transfer to finish".into());
            }
            files.push((
                path.clone(),
                metadata.len(),
                modified
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos(),
            ));
        }
        Ok(Self { files })
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub platform: Option<String>,
    pub platform_label: String,
    pub engine: Option<String>,
    pub path: PathBuf,
    pub optical: bool,
    pub available: bool,
    pub unavailable_reason: Option<String>,
    pub evidence: String,
    pub serial: Option<String>,
    pub experimental: bool,
    #[serde(skip)]
    pub fingerprint: Fingerprint,
    #[serde(skip)]
    pub dependencies: Vec<PathBuf>,
    #[serde(skip)]
    pub disc: Option<optical::Disc>,
    #[serde(skip)]
    pub unsafe_manifest: bool,
}
#[derive(Clone, Default, Serialize)]
pub struct Snapshot {
    pub games: Vec<Game>,
    pub diagnostics: Vec<String>,
    pub scanning: bool,
    pub configuration_path: String,
}
#[derive(Clone, Deserialize, Serialize)]
struct Override {
    platform: String,
    fingerprint: Fingerprint,
}
type Overrides = BTreeMap<String, Override>;
#[derive(Default)]
pub struct Scanner {
    cache: HashMap<String, (Fingerprint, Detection)>,
    configuration_key: String,
    failures: HashMap<String, (Fingerprint, String, Instant)>,
}
pub fn identifier(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    format!("media-{:x}", Sha256::digest(path.as_os_str().as_bytes()))
}
pub fn executable_exists(program: &str, environment: &BTreeMap<String, String>) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let executable = |path: &Path| {
        path.metadata()
            .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
    };
    if program.contains('/') {
        return Path::new(program).is_absolute() && executable(Path::new(program));
    }
    let search = environment
        .get("PATH")
        .map(std::ffi::OsString::from)
        .or_else(|| std::env::var_os("PATH"));
    search.is_some_and(|search| {
        std::env::split_paths(&search)
            .filter(|directory| directory.is_absolute())
            .any(|directory| executable(&directory.join(program)))
    })
}
pub fn availability(game: &Game, configuration: &Configuration) -> Option<String> {
    let Some(platform) = game.platform.as_deref().and_then(catalog::platform) else {
        return Some("Needs identification".into());
    };
    let engine = configuration.engine_for(platform, &game.id);
    if !engine.enabled {
        return Some("Configure and enable this emulator profile in emulators.toml".into());
    }
    if game.optical && engine.disc_arguments.is_none() {
        return Some("Direct-disc launcher not configured for this platform".into());
    }
    if !executable_exists(engine.program_for(game.optical), &engine.environment) {
        return Some(format!(
            "Install or configure {}",
            engine.program_for(game.optical)
        ));
    }
    if let Some(required) = engine.requires.iter().find(|required| !required.exists()) {
        return Some(format!(
            "Required firmware/core/file missing: {}",
            required.display()
        ));
    }
    let arguments = if game.optical {
        engine.disc_arguments.as_ref().unwrap()
    } else {
        &engine.arguments
    };
    if let Some(core) = arguments
        .windows(2)
        .find(|arguments| arguments[0] == "-L")
        .map(|arguments| &arguments[1])
    {
        if !Path::new(core).is_file() {
            return Some("Required RetroArch core is missing".into());
        }
    }
    None
}
fn overrides_path() -> Result<PathBuf, String> {
    dirs::data_dir()
        .filter(|directory| directory.is_absolute())
        .map(|directory| directory.join(OVERRIDES_NAME))
        .ok_or_else(|| "XDG_DATA_HOME must be absolute".into())
}
fn overrides() -> Result<Overrides, String> {
    let path = overrides_path()?;
    match std::fs::metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(error.to_string()),
        Ok(metadata) if metadata.len() > MAXIMUM_OVERRIDES_BYTES => {
            Err("Media override file is too large".into())
        }
        _ => serde_json::from_slice(&std::fs::read(path).map_err(|error| error.to_string())?)
            .map_err(|error| error.to_string()),
    }
}
pub fn save_override(game: &Game, platform: Option<&str>) -> Result<(), String> {
    use std::io::Write;
    if game.optical {
        return Err("Physical discs must be identified from their current contents".into());
    }
    let mut overrides = overrides()?;
    if let Some(platform) = platform {
        if catalog::platform(platform).is_none() {
            return Err("Unknown platform".into());
        }
        if game.unsafe_manifest {
            return Err(
                "Repair the unsafe or incomplete media manifest before assigning a platform".into(),
            );
        }
        overrides.insert(
            game.id.clone(),
            Override {
                platform: platform.into(),
                fingerprint: Fingerprint::read(&game.dependencies)?,
            },
        );
    } else {
        overrides.remove(&game.id);
    }
    let destination = overrides_path()?;
    let directory = destination.parent().ok_or("Missing state directory")?;
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let mut temporary =
        tempfile::NamedTempFile::new_in(directory).map_err(|error| error.to_string())?;
    temporary
        .write_all(&serde_json::to_vec(&overrides).map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?;
    temporary
        .persist(destination)
        .map_err(|error| error.to_string())?;
    Ok(())
}
fn title(path: &Path) -> String {
    path.file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("Untitled media")
        .chars()
        .filter(|character| !character.is_control())
        .take(120)
        .collect()
}
fn game(
    path: PathBuf,
    detection: Detection,
    configuration: &Configuration,
    fingerprint: Fingerprint,
    dependencies: Vec<PathBuf>,
    disc: Option<optical::Disc>,
) -> Game {
    let platform = detection.platform.as_deref().and_then(catalog::platform);
    let mut game = Game {
        id: identifier(&path),
        title: detection
            .title
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| title(&path)),
        platform: detection.platform.clone(),
        platform_label: platform
            .map(|platform| platform.label)
            .unwrap_or("Unidentified media")
            .into(),
        engine: platform.map(|platform| {
            configuration
                .engine_for(platform, &identifier(&path))
                .program_for(disc.is_some())
                .to_string()
        }),
        path,
        optical: disc.is_some(),
        available: false,
        unavailable_reason: None,
        evidence: detection.evidence,
        serial: detection.serial,
        experimental: platform.is_some_and(|platform| platform.experimental),
        fingerprint,
        dependencies,
        disc,
        unsafe_manifest: false,
    };
    game.unavailable_reason = availability(&game, configuration);
    game.available = game.unavailable_reason.is_none();
    game
}
impl Scanner {
    pub fn clear_probes(&mut self) {
        self.cache.clear();
        self.failures.clear();
    }
    pub fn scan(
        &mut self,
        configuration: &Configuration,
        discs: Result<Vec<optical::Disc>, String>,
    ) -> Snapshot {
        let configuration_key = format!(
            "{}:{}:{}",
            configuration.detector,
            configuration.iso_inspector,
            configuration.detector_timeout_seconds
        );
        if self.configuration_key != configuration_key {
            self.cache.clear();
            self.failures.clear();
            self.configuration_key = configuration_key;
        }
        let (candidates, mut diagnostics) = media::candidates(&configuration.roots);
        let overrides = overrides().unwrap_or_else(|error| {
            diagnostics.push(error);
            BTreeMap::new()
        });
        let mut games = Vec::new();
        let primary_available = executable_exists(&configuration.detector, &BTreeMap::new());
        let detector_available =
            primary_available || executable_exists(&configuration.iso_inspector, &BTreeMap::new());
        if !primary_available {
            diagnostics.push(format!("Install rom-properties rpcli, or configure a compatible detector in emulators.toml ({})", configuration.detector));
        }
        let deadline = Instant::now() + Duration::from_secs(SCAN_BUDGET_SECONDS);
        let mut pending = false;
        for (path, media) in candidates {
            let identifier = identifier(&path);
            let inspected = media.as_ref().ok().cloned();
            let (probe, dependencies, manifest_error) = match media {
                Ok(media) => {
                    let mut dependencies = vec![media.path];
                    dependencies.extend(media.dependencies);
                    (media.probe, dependencies, None)
                }
                Err(error) => (path.clone(), vec![path.clone()], Some(error)),
            };
            let fingerprint = Fingerprint::read(&dependencies);
            let mut reason = manifest_error
                .clone()
                .or_else(|| fingerprint.as_ref().err().cloned());
            let fingerprint = fingerprint.unwrap_or_default();
            let detection = if reason.is_some() {
                Detection::default()
            } else if let Some((_, detection)) = self
                .cache
                .get(&identifier)
                .filter(|(cached, _)| cached == &fingerprint)
            {
                detection.clone()
            } else if let Some((_, error, attempted)) =
                self.failures
                    .get(&identifier)
                    .filter(|(cached, _, attempted)| {
                        cached == &fingerprint
                            && attempted.elapsed() < Duration::from_secs(FAILED_PROBE_RETRY_SECONDS)
                    })
            {
                let _ = attempted;
                reason = Some(error.clone());
                Detection::default()
            } else if Instant::now() >= deadline {
                pending = true;
                reason = Some("Waiting for identification".into());
                Detection::default()
            } else if detector_available || probe.is_dir() {
                match inspected
                    .as_ref()
                    .map(|media| detector::detect_media(media, configuration))
                    .unwrap_or_else(|| detector::detect(&probe, configuration))
                {
                    Ok(detection) => {
                        self.cache
                            .insert(identifier.clone(), (fingerprint.clone(), detection.clone()));
                        detection
                    }
                    Err(error) => {
                        self.failures.insert(
                            identifier.clone(),
                            (fingerprint.clone(), error.clone(), Instant::now()),
                        );
                        reason = Some(error);
                        Detection::default()
                    }
                }
            } else {
                Detection::default()
            };
            let detection = if reason.is_none() {
                overrides
                    .get(&identifier)
                    .filter(|saved| saved.fingerprint == fingerprint)
                    .map(|saved| Detection {
                        platform: Some(saved.platform.clone()),
                        evidence: "User-confirmed platform".into(),
                        ..Detection::default()
                    })
                    .unwrap_or(detection)
            } else if inspected
                .as_ref()
                .is_some_and(|media| media.playlist_probes.is_empty())
                && manifest_error.is_none()
            {
                if let Some(saved) = overrides.get(&identifier).filter(|saved| {
                    saved.fingerprint == fingerprint && !fingerprint.files.is_empty()
                }) {
                    reason = None;
                    Detection {
                        platform: Some(saved.platform.clone()),
                        evidence: "User-confirmed platform".into(),
                        ..Detection::default()
                    }
                } else {
                    detection
                }
            } else {
                detection
            };
            let mut game = game(
                path,
                detection,
                configuration,
                fingerprint,
                dependencies,
                None,
            );
            game.unsafe_manifest = manifest_error.is_some();
            if let Some(reason) = reason {
                game.available = false;
                game.unavailable_reason = Some(reason);
            }
            games.push(game);
        }
        self.cache
            .retain(|identifier, _| games.iter().any(|game| &game.id == identifier));
        self.failures
            .retain(|identifier, _| games.iter().any(|game| &game.id == identifier));
        if configuration.optical_discs {
            match discs {
                Err(error) => diagnostics.push(error),
                Ok(discs) => {
                    for disc in discs {
                        let detection = detector::detect(&disc.device, configuration)
                            .unwrap_or_else(|error| Detection {
                                evidence: error,
                                ..Detection::default()
                            });
                        let mut game = game(
                            disc.device.clone(),
                            detection,
                            configuration,
                            Fingerprint::default(),
                            Vec::new(),
                            Some(disc),
                        );
                        if let Some(disc) = &game.disc {
                            if !disc.label.is_empty() {
                                game.title = disc.label.clone();
                            }
                        }
                        if game.platform.is_none() {
                            game.unavailable_reason = Some("Disc unreadable or unidentified; check drive, permissions and detector support".into());
                        }
                        games.push(game);
                    }
                }
            }
        }
        Snapshot {
            games,
            diagnostics: diagnostics.into_iter().take(MAXIMUM_DIAGNOSTICS).collect(),
            scanning: pending,
            configuration_path: configuration::path()
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
        }
    }
}
