use super::catalog::{self, Platform};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

const CONFIGURATION_NAME: &str = "gaming-console/emulators.toml";
const MAXIMUM_ROOTS: usize = 16;
const MAXIMUM_ARGUMENTS: usize = 64;
const MAXIMUM_CONFIGURATION_BYTES: u64 = 262_144;
const DEFAULT_DETECTOR: &str = "rpcli";
const DEFAULT_ISO_INSPECTOR: &str = "isoinfo";
const DEFAULT_GAME_DIRECTORY: &str = "Games";
const DEFAULT_DETECTOR_TIMEOUT_SECONDS: u64 = 8;

#[derive(Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Engine {
    pub enabled: bool,
    pub program: String,
    pub arguments: Vec<String>,
    pub disc_arguments: Option<Vec<String>>,
    pub disc_program: Option<String>,
    pub environment: BTreeMap<String, String>,
    pub requires: Vec<PathBuf>,
    pub experimental: bool,
    pub version_arguments: Option<Vec<String>>,
}
impl Default for Engine {
    fn default() -> Self {
        Self {
            enabled: true,
            program: String::new(),
            arguments: Vec::new(),
            disc_arguments: None,
            disc_program: None,
            environment: BTreeMap::new(),
            requires: Vec::new(),
            experimental: false,
            version_arguments: None,
        }
    }
}
impl Engine {
    pub fn program_for(&self, optical: bool) -> &str {
        if optical {
            self.disc_program.as_deref().unwrap_or(&self.program)
        } else {
            &self.program
        }
    }
    pub fn for_platform(platform: &Platform) -> Self {
        Self {
            program: platform.program.into(),
            arguments: platform
                .arguments
                .iter()
                .map(|argument| (*argument).into())
                .collect(),
            disc_program: if platform.id == "ps1" {
                Some("duckstation-qt".into())
            } else {
                None
            },
            disc_arguments: match platform.id {
                "ps1" => Some(
                    ["-fullscreen", "-batch", "--", catalog::DEVICE_PLACEHOLDER]
                        .map(String::from)
                        .into(),
                ),
                "ps2" => Some(
                    [
                        "-fullscreen",
                        "-batch",
                        "-disc",
                        catalog::DEVICE_PLACEHOLDER,
                    ]
                    .map(String::from)
                    .into(),
                ),
                _ => None,
            },
            experimental: platform.experimental,
            enabled: !platform.experimental
                && !matches!(
                    platform.id,
                    "arcade" | "dos" | "amiga" | "atarist" | "commodore"
                ),
            ..Self::default()
        }
    }
}

#[derive(Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Configuration {
    pub roots: Vec<PathBuf>,
    pub detector: String,
    pub iso_inspector: String,
    pub detector_timeout_seconds: u64,
    pub optical_discs: bool,
    pub import_directory: Option<PathBuf>,
    pub environment: BTreeMap<String, String>,
    pub engines: BTreeMap<String, Engine>,
    pub games: BTreeMap<String, Engine>,
}
impl Default for Configuration {
    fn default() -> Self {
        Self {
            roots: dirs::home_dir()
                .map(|directory| vec![directory.join(DEFAULT_GAME_DIRECTORY)])
                .unwrap_or_default(),
            detector: DEFAULT_DETECTOR.into(),
            iso_inspector: DEFAULT_ISO_INSPECTOR.into(),
            detector_timeout_seconds: DEFAULT_DETECTOR_TIMEOUT_SECONDS,
            optical_discs: true,
            import_directory: None,
            environment: BTreeMap::new(),
            engines: BTreeMap::new(),
            games: BTreeMap::new(),
        }
    }
}
impl Configuration {
    pub fn engine(&self, platform: &Platform) -> Engine {
        self.engine_for(platform, "")
    }
    pub fn engine_for(&self, platform: &Platform, identifier: &str) -> Engine {
        let mut engine = self
            .games
            .get(identifier)
            .cloned()
            .or_else(|| self.engines.get(platform.id).cloned())
            .unwrap_or_else(|| Engine::for_platform(platform));
        let mut environment = self.environment.clone();
        environment.extend(engine.environment);
        engine.environment = environment;
        engine
    }
    pub fn validate(self) -> Result<Self, String> {
        if self
            .import_directory
            .as_ref()
            .is_some_and(|path| !path.is_absolute())
        {
            return Err("Disc import directory must be absolute".into());
        }
        if self.environment.iter().any(|(name, value)| {
            name.is_empty() || name.contains(['=', '\0']) || value.contains('\0')
        }) {
            return Err("Invalid shared emulator environment".into());
        }
        if self.roots.len() > MAXIMUM_ROOTS || self.roots.iter().any(|root| !root.is_absolute()) {
            return Err("Emulator roots must be absolute, with at most 16 directories".into());
        }
        if self.iso_inspector.is_empty()
            || self.iso_inspector.contains('\0')
            || self.detector.is_empty()
            || self.detector.contains('\0')
            || !(1..=30).contains(&self.detector_timeout_seconds)
        {
            return Err("Invalid detector program or timeout (1–30 seconds)".into());
        }
        for identifier in self.games.keys() {
            if identifier.strip_prefix("media-").is_none_or(|digest| {
                digest.len() != 64
                    || !digest
                        .chars()
                        .all(|character| character.is_ascii_hexdigit())
            }) {
                return Err(
                    "Per-game settings require a media identifier from --scan-library".into(),
                );
            }
        }
        for (identifier, engine) in self.engines.iter().chain(self.games.iter()) {
            if !self.games.contains_key(identifier) && catalog::platform(identifier).is_none() {
                return Err(format!("Unknown emulator platform: {identifier}"));
            }
            if engine
                .disc_program
                .as_ref()
                .is_some_and(|program| program.trim().is_empty() || program.contains('\0'))
                || engine.program.trim().is_empty()
                || engine.program.contains('\0')
            {
                return Err(format!("Missing or invalid program for {identifier}"));
            }
            if engine.version_arguments.as_ref().is_some_and(|arguments| {
                arguments.len() > MAXIMUM_ARGUMENTS
                    || arguments.iter().any(|argument| argument.contains('\0'))
            }) {
                return Err(format!("Invalid version arguments for {identifier}"));
            }
            for arguments in std::iter::once(&engine.arguments).chain(engine.disc_arguments.iter())
            {
                if arguments.len() > MAXIMUM_ARGUMENTS
                    || arguments.iter().any(|argument| argument.contains('\0'))
                {
                    return Err(format!("Invalid arguments for {identifier}"));
                }
                if !arguments.iter().any(|argument| {
                    argument == catalog::CONTENT_PLACEHOLDER
                        || argument == catalog::DEVICE_PLACEHOLDER
                }) {
                    return Err(format!("{identifier} arguments must include a standalone {{content}} or {{device}}"));
                }
            }
            if engine
                .requires
                .iter()
                .any(|required| !required.is_absolute())
                || engine.environment.iter().any(|(name, value)| {
                    name.is_empty() || name.contains(['=', '\0']) || value.contains('\0')
                })
            {
                return Err(format!(
                    "Invalid requirements or environment for {identifier}"
                ));
            }
        }
        Ok(self)
    }
}
pub fn path() -> Result<PathBuf, String> {
    let directory = dirs::config_dir()
        .filter(|directory| directory.is_absolute())
        .ok_or("XDG_CONFIG_HOME must be absolute")?;
    Ok(directory.join(CONFIGURATION_NAME))
}
pub fn load() -> Result<Configuration, String> {
    let path = path()?;
    match std::fs::metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Configuration::default().validate()
        }
        Err(error) => return Err(error.to_string()),
        Ok(metadata) if metadata.len() > MAXIMUM_CONFIGURATION_BYTES => {
            return Err("Emulator configuration is too large".into())
        }
        _ => {}
    }
    let contents = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    toml::from_str::<Configuration>(&contents)
        .map_err(|error| format!("Invalid emulators.toml: {error}"))?
        .validate()
}
