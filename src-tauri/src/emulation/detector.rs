use super::{catalog, configuration::Configuration, tool};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{path::Path, time::Duration};

const JSON_SYSTEM: &str = "system";
const JSON_FILE_TYPE: &str = "filetype";
const JSON_FIELDS: &str = "fields";
const JSON_FIELD_NAME: &str = "/desc/name";
const JSON_FIELD_DATA: &str = "data";
const GAME_FILE_TYPES: &[&str] = &[
    "disc image",
    "rom image",
    "disc",
    "rom",
    "executable",
    "application",
];
const TITLE_FIELDS: &[&str] = &["title", "game title", "internal name", "name"];
const SERIAL_FIELDS: &[&str] = &[
    "game id",
    "title id",
    "serial number",
    "serial",
    "product code",
    "game code",
];
const MAXIMUM_TITLE_CHARACTERS: usize = 120;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Detection {
    pub platform: Option<String>,
    pub title: Option<String>,
    pub serial: Option<String>,
    pub evidence: String,
}
fn field(document: &Value, candidates: &[&str]) -> Option<String> {
    document
        .get(JSON_FIELDS)?
        .as_array()?
        .iter()
        .find_map(|field| {
            let name = field
                .pointer(JSON_FIELD_NAME)?
                .as_str()?
                .trim_end_matches(':')
                .to_lowercase();
            if !candidates.contains(&name.as_str()) {
                return None;
            }
            field
                .get(JSON_FIELD_DATA)?
                .as_str()
                .map(readable)
                .filter(|value| !value.is_empty())
        })
}
fn readable(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_control())
        .take(MAXIMUM_TITLE_CHARACTERS)
        .collect::<String>()
        .trim()
        .to_string()
}
pub fn parse(contents: &str) -> Result<Detection, String> {
    let documents: Value = serde_json::from_str(contents)
        .map_err(|error| format!("Invalid detector JSON: {error}"))?;
    let documents = documents
        .as_array()
        .ok_or("Detector must return a JSON array")?;
    if documents.len() != 1 {
        return Err("Detector must return exactly one result per input".into());
    }
    let document = &documents[0];
    if let Some(error) = document.get("error") {
        return Err(format!("Media was not recognized: {error}"));
    }
    let system = document
        .get(JSON_SYSTEM)
        .and_then(Value::as_str)
        .ok_or("Detector returned no system")?;
    let file_type = document
        .get(JSON_FILE_TYPE)
        .and_then(Value::as_str)
        .ok_or("Detector returned no file type")?;
    let normalized_type = file_type.to_lowercase();
    let accepted_type = GAME_FILE_TYPES
        .iter()
        .any(|accepted| normalized_type.contains(accepted));
    let rejected_type = ["save", "firmware", "bios", "texture", "audio", "music"]
        .iter()
        .any(|rejected| normalized_type.contains(rejected));
    let platform = if accepted_type && !rejected_type {
        catalog::identify(system).map(|platform| platform.id.to_string())
    } else {
        None
    };
    Ok(Detection {
        platform,
        title: field(document, TITLE_FIELDS),
        serial: field(document, SERIAL_FIELDS),
        evidence: format!("{} · {}", readable(system), readable(file_type)),
    })
}
pub(super) fn iso_layout(listing: &str, boot_configuration: &str) -> Detection {
    let files: Vec<String> = listing
        .lines()
        .map(|line| line.trim().trim_end_matches(";1").to_ascii_uppercase())
        .collect();
    let contains = |path: &str| files.iter().any(|entry| entry == path);
    let mut platform = None;
    let mut serial = None;
    for line in boot_configuration.lines() {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let system = match name.trim().to_ascii_uppercase().as_str() {
            "BOOT2" => "ps2",
            "BOOT" => "ps1",
            _ => continue,
        };
        let value = value.trim().trim_matches('"').to_ascii_uppercase();
        let Some((device, executable)) = value.split_once(':') else {
            continue;
        };
        if !matches!(device, "CDROM" | "CDROM0") {
            continue;
        }
        let executable = format!(
            "/{}",
            executable
                .replace('\\', "/")
                .trim_start_matches('/')
                .trim_end_matches(";1")
        );
        if contains(&executable) {
            serial = Some(executable.trim_start_matches('/').to_string());
            platform = Some(system.to_string());
            break;
        }
    }
    if platform.is_none()
        && contains("/PSP_GAME/PARAM.SFO")
        && contains("/PSP_GAME/SYSDIR/EBOOT.BIN")
        && contains("/UMD_DATA.BIN")
    {
        platform = Some("psp".into());
    }
    if platform.is_none()
        && contains("/PS3_DISC.SFB")
        && contains("/PS3_GAME/PARAM.SFO")
        && contains("/PS3_GAME/USRDIR/EBOOT.BIN")
    {
        platform = Some("ps3".into());
    }
    Detection {
        platform,
        serial,
        evidence: "isoinfo filesystem and boot-layout inspection".into(),
        ..Detection::default()
    }
}
fn inspect_iso(path: &Path, configuration: &Configuration) -> Result<Detection, String> {
    let content = path.to_str().ok_or("Media path is not valid UTF-8")?;
    let timeout = Duration::from_secs(configuration.detector_timeout_seconds);
    let listing = tool::output(
        &configuration.iso_inspector,
        &["-i".into(), content.into(), "-f".into()],
        timeout,
    )?;
    let boot = if listing
        .lines()
        .any(|line| line.eq_ignore_ascii_case("/SYSTEM.CNF;1"))
    {
        tool::output(
            &configuration.iso_inspector,
            &[
                "-i".into(),
                content.into(),
                "-x".into(),
                "/SYSTEM.CNF;1".into(),
            ],
            timeout,
        )?
    } else {
        String::new()
    };
    Ok(iso_layout(&listing, &boot))
}
pub fn detect(path: &Path, configuration: &Configuration) -> Result<Detection, String> {
    if path.is_dir()
        && super::media::PS3_MARKERS
            .iter()
            .all(|marker| path.join(marker).is_file())
    {
        return Ok(Detection {
            platform: Some("ps3".into()),
            evidence: "Validated PS3 disc folder layout".into(),
            ..Detection::default()
        });
    }
    let arguments = vec![
        "-j".into(),
        path.to_str().ok_or("Media path is not valid UTF-8")?.into(),
    ];
    let primary = tool::output(
        &configuration.detector,
        &arguments,
        Duration::from_secs(configuration.detector_timeout_seconds),
    )
    .and_then(|output| parse(&output));
    if primary
        .as_ref()
        .is_ok_and(|detection| detection.platform.is_some())
    {
        return primary;
    }
    let secondary = inspect_iso(path, configuration);
    match (primary, secondary) {
        (_, Ok(detection)) if detection.platform.is_some() => Ok(detection),
        (Ok(detection), _) => Ok(detection),
        (_, Ok(detection)) => Ok(detection),
        (Err(primary), Err(secondary)) => {
            Err(format!("Cannot identify media: {primary}; {secondary}"))
        }
    }
}

pub fn detect_media(
    media: &super::media::Media,
    configuration: &Configuration,
) -> Result<Detection, String> {
    if media.playlist_probes.is_empty() {
        return detect(&media.probe, configuration);
    }
    let mut first: Option<Detection> = None;
    for probe in &media.playlist_probes {
        let detection = detect(probe, configuration)?;
        let platform = detection
            .platform
            .as_deref()
            .ok_or("Every playlist disc must be identified; keep unknown discs separate")?;
        if let Some(first) = &first {
            if first.platform.as_deref() != Some(platform) {
                return Err("Playlist contains discs for different platforms; separate them before launching".into());
            }
        } else {
            first = Some(detection);
        }
    }
    first.ok_or_else(|| "Disc playlist is empty".into())
}
