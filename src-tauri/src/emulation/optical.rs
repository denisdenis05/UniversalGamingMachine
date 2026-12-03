use serde::Serialize;
use std::{collections::HashMap, path::PathBuf, time::Duration};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::{OwnedObjectPath, OwnedValue},
};

const UDISKS_SERVICE: &str = "org.freedesktop.UDisks2";
const UDISKS_PATH: &str = "/org/freedesktop/UDisks2";
const BLOCK_INTERFACE: &str = "org.freedesktop.UDisks2.Block";
const DRIVE_INTERFACE: &str = "org.freedesktop.UDisks2.Drive";
const OBJECT_MANAGER_INTERFACE: &str = "org.freedesktop.DBus.ObjectManager";
const DBUS_TIMEOUT_SECONDS: u64 = 3;
type Interfaces = HashMap<String, HashMap<String, OwnedValue>>;
type Objects = HashMap<OwnedObjectPath, Interfaces>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Disc {
    pub device: PathBuf,
    pub drive: String,
    pub label: String,
    pub media_detected_at: u64,
    pub media_type: String,
    pub size_bytes: u64,
    pub audio_tracks: u32,
}
fn boolean(properties: &HashMap<String, OwnedValue>, name: &str) -> bool {
    properties
        .get(name)
        .and_then(|value| bool::try_from(value).ok())
        .unwrap_or(false)
}
fn connection() -> Result<Connection, String> {
    zbus::blocking::connection::Builder::system()
        .and_then(|builder| {
            builder
                .method_timeout(Duration::from_secs(DBUS_TIMEOUT_SECONDS))
                .build()
        })
        .map_err(|error| format!("UDisks2 system bus unavailable: {error}"))
}
pub fn list() -> Result<Vec<Disc>, String> {
    let connection = connection()?;
    let manager = Proxy::new(
        &connection,
        UDISKS_SERVICE,
        UDISKS_PATH,
        OBJECT_MANAGER_INTERFACE,
    )
    .map_err(|error| error.to_string())?;
    let objects: Objects = manager
        .call("GetManagedObjects", &())
        .map_err(|error| format!("UDisks2 unavailable: {error}"))?;
    Ok(parse_objects(&objects))
}
pub(super) fn parse_objects(objects: &Objects) -> Vec<Disc> {
    let mut discs = Vec::new();
    for interfaces in objects.values() {
        let Some(block) = interfaces.get(BLOCK_INTERFACE) else {
            continue;
        };
        let Some(drive_path) = block
            .get("Drive")
            .and_then(|value| OwnedObjectPath::try_from(value.try_clone().ok()?).ok())
        else {
            continue;
        };
        let Some(drive) = objects
            .iter()
            .find(|(path, _)| path.as_str() == drive_path.as_str())
            .and_then(|(_, interfaces)| interfaces.get(DRIVE_INTERFACE))
        else {
            continue;
        };
        if !boolean(drive, "Optical") || !boolean(drive, "MediaAvailable") {
            continue;
        }
        let Some(bytes) = block
            .get("PreferredDevice")
            .and_then(|value| Vec::<u8>::try_from(value.try_clone().ok()?).ok())
        else {
            continue;
        };
        let bytes = bytes.strip_suffix(&[0]).unwrap_or(&bytes);
        let Ok(device) = std::str::from_utf8(bytes) else {
            continue;
        };
        if !device.starts_with("/dev/") {
            continue;
        }
        let label = block
            .get("IdLabel")
            .and_then(|value| <&str>::try_from(value).ok())
            .unwrap_or("Optical disc");
        discs.push(Disc {
            device: device.into(),
            drive: drive_path.to_string(),
            media_detected_at: drive
                .get("TimeMediaDetected")
                .and_then(|value| u64::try_from(value).ok())
                .unwrap_or_default(),
            media_type: drive
                .get("Media")
                .and_then(|value| <&str>::try_from(value).ok())
                .unwrap_or_default()
                .into(),
            audio_tracks: drive
                .get("OpticalNumAudioTracks")
                .and_then(|value| u32::try_from(value).ok())
                .unwrap_or(u32::MAX),
            size_bytes: block
                .get("Size")
                .and_then(|value| u64::try_from(value).ok())
                .unwrap_or_default(),
            label: label
                .chars()
                .filter(|character| !character.is_control())
                .collect(),
        });
    }
    discs
}
pub fn eject(disc: &Disc) -> Result<(), String> {
    let connection = connection()?;
    let drive = Proxy::new(
        &connection,
        UDISKS_SERVICE,
        disc.drive.as_str(),
        DRIVE_INTERFACE,
    )
    .map_err(|error| error.to_string())?;
    let options: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
    drive
        .call::<_, _, ()>("Eject", &(options,))
        .map_err(|error| format!("Cannot eject disc: {error}"))
}
