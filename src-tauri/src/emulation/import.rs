use super::{configuration::Configuration, detector, jobs::Job, media, optical::Disc, tool};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime},
};

const READ_POLL_MILLISECONDS: u64 = 200;
const MAXIMUM_READ_SECONDS: u64 = 21_600;
const MAXIMUM_IDLE_SECONDS: u64 = 180;
const OPTICAL_SECTOR_BYTES: u64 = 2048;
const SPACE_RESERVE_BYTES: u64 = 67_108_864;
const TOOL_TIMEOUT_SECONDS: u64 = 8;
const DISC_IMAGE_NAME: &str = "disc.iso";
const CD_IMAGE_NAME: &str = "disc.bin";
const CD_RAW_IMAGE_NAME: &str = "raw-disc.bin";
const CD_CUE_NAME: &str = "disc.cue";
const CD_TOC_NAME: &str = "disc.toc";
const MAP_NAME: &str = "disc.map";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Method {
    RawCd,
    DataImage,
}
pub fn method(disc: &Disc, platform: &str) -> Result<Method, String> {
    if disc.media_type.starts_with("optical_cd")
        && matches!(platform, "ps1" | "segacd" | "saturn" | "pcenginecd" | "3do")
    {
        return Ok(Method::RawCd);
    }
    if (disc.media_type.starts_with("optical_dvd")
        || (disc.media_type.starts_with("optical_cd") && disc.audio_tracks == 0))
        && platform == "ps2"
        && disc.size_bytes > 0
    {
        return Ok(Method::DataImage);
    }
    Err("Import is available for identified supported CDs and PS2 data DVDs. Encrypted/proprietary media needs its dedicated external dumping tool.".into())
}
pub fn destination(configuration: &Configuration) -> Result<PathBuf, String> {
    let configured = configuration
        .import_directory
        .as_ref()
        .ok_or("Set import_directory inside a configured media root in emulators.toml")?;
    let directory = configured
        .canonicalize()
        .map_err(|error| format!("Import directory unavailable: {error}"))?;
    if !directory.is_dir()
        || !configuration
            .roots
            .iter()
            .filter_map(|root| root.canonicalize().ok())
            .any(|root| directory.starts_with(root))
    {
        return Err(
            "Import directory must be an existing directory inside an approved media root".into(),
        );
    }
    Ok(directory)
}
pub fn available_space(directory: &Path) -> Result<u64, String> {
    let output = tool::output(
        "df",
        &[
            "-B1".into(),
            "--output=avail".into(),
            "--".into(),
            directory.to_str().ok_or("Invalid import path")?.into(),
        ],
        Duration::from_secs(TOOL_TIMEOUT_SECONDS),
    )?;
    output
        .lines()
        .last()
        .and_then(|line| line.trim().parse().ok())
        .ok_or_else(|| "Cannot determine available import storage".into())
}
pub fn run_reader(
    program: &str,
    arguments: &[String],
    directory: &Path,
    image: &Path,
    total: Option<u64>,
    job: &Job,
) -> Result<(), String> {
    job.check()?;
    let mut child = Command::new(program)
        .args(arguments)
        .current_dir(directory)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Cannot start {program}: {error}"))?;
    let started = Instant::now();
    let mut last_progress = Instant::now();
    let mut previous_bytes = 0;
    let result = loop {
        let bytes = std::fs::metadata(image)
            .map(|metadata| metadata.len())
            .unwrap_or_default();
        if bytes != previous_bytes {
            last_progress = Instant::now();
            previous_bytes = bytes;
        }
        job.progress(bytes, total, "Reading disc to storage…");
        if let Err(error) = job.check() {
            break Err(error);
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                break if status.success() {
                    Ok(())
                } else {
                    Err(format!(
                        "{program} failed ({status}); check drive access, media and free space"
                    ))
                }
            }
            Err(error) => break Err(error.to_string()),
            _ => {}
        }
        if started.elapsed() > Duration::from_secs(MAXIMUM_READ_SECONDS)
            || last_progress.elapsed() > Duration::from_secs(MAXIMUM_IDLE_SECONDS)
        {
            break Err("Disc reader stopped making progress or exceeded its time limit".into());
        }
        std::thread::sleep(Duration::from_millis(READ_POLL_MILLISECONDS));
    };
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}
pub fn read_disc(
    disc: &Disc,
    method: Method,
    directory: &Path,
    job: &Job,
) -> Result<PathBuf, String> {
    let device = disc.device.to_str().ok_or("Invalid optical device")?;
    match method {
        Method::DataImage => {
            let image = directory.join(DISC_IMAGE_NAME);
            let arguments = vec![
                "--no-scrape".into(),
                "--retry-passes=0".into(),
                format!("--sector-size={OPTICAL_SECTOR_BYTES}"),
                format!("--size={}", disc.size_bytes),
                "--".into(),
                device.into(),
                DISC_IMAGE_NAME.into(),
                MAP_NAME.into(),
            ];
            run_reader(
                "ddrescue",
                &arguments,
                directory,
                &image,
                Some(disc.size_bytes),
                job,
            )?;
            job.check()?;
            tool::output(
                "ddrescuelog",
                &[
                    "--done-status".into(),
                    format!("--size={}", disc.size_bytes),
                    "--".into(),
                    directory.join(MAP_NAME).display().to_string(),
                ],
                Duration::from_secs(TOOL_TIMEOUT_SECONDS),
            )?;
            if std::fs::metadata(&image)
                .map_err(|error| error.to_string())?
                .len()
                != disc.size_bytes
            {
                return Err("Imported image size does not match the disc".into());
            }
            Ok(image)
        }
        Method::RawCd => {
            let image = directory.join(CD_RAW_IMAGE_NAME);
            run_reader(
                "cdrdao",
                &[
                    "read-cd".into(),
                    "--read-raw".into(),
                    "--device".into(),
                    device.into(),
                    "--datafile".into(),
                    CD_RAW_IMAGE_NAME.into(),
                    CD_TOC_NAME.into(),
                ],
                directory,
                &image,
                None,
                job,
            )?;
            job.check()?;
            convert_cd("toc2cue", directory, job)
        }
    }
}
pub fn convert_cd(program: &str, directory: &Path, job: &Job) -> Result<PathBuf, String> {
    run_reader(
        program,
        &[
            "-s".into(),
            "-C".into(),
            CD_IMAGE_NAME.into(),
            CD_TOC_NAME.into(),
            CD_CUE_NAME.into(),
        ],
        directory,
        &directory.join(CD_IMAGE_NAME),
        None,
        job,
    )?;
    let cue = directory.join(CD_CUE_NAME);
    media::inspect(&cue, directory)?;
    std::fs::remove_file(directory.join(CD_RAW_IMAGE_NAME)).map_err(|error| error.to_string())?;
    std::fs::remove_file(directory.join(CD_TOC_NAME)).map_err(|error| error.to_string())?;
    Ok(cue)
}
pub fn import(
    disc: &Disc,
    platform: &str,
    configuration: &Configuration,
    job: &Job,
) -> Result<String, String> {
    let method = method(disc, platform)?;
    let destination = destination(configuration)?;
    let required = disc
        .size_bytes
        .checked_mul(if method == Method::RawCd { 3 } else { 1 })
        .and_then(|bytes| bytes.checked_add(SPACE_RESERVE_BYTES))
        .ok_or("Disc size is too large")?;
    if disc.size_bytes == 0 || available_space(&destination)? < required {
        return Err("Not enough storage space or disc size unavailable".into());
    }
    let staging = tempfile::Builder::new()
        .prefix(media::IMPORT_STAGING_PREFIX)
        .tempdir_in(&destination)
        .map_err(|error| error.to_string())?;
    let content = read_disc(disc, method, staging.path(), job)?;
    job.check()?;
    let inspected = media::inspect(&content, staging.path())?;
    let detection = detector::detect_media(&inspected, configuration)?;
    if detection.platform.as_deref() != Some(platform) {
        return Err("Imported media could not be verified as the original platform; incomplete import removed".into());
    }
    if !super::optical::list()?
        .iter()
        .any(|current| current == disc)
    {
        return Err("Disc changed or was removed during import".into());
    }
    job.check()?;
    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let final_directory = destination.join(format!("disc-{platform}-{timestamp}"));
    std::fs::rename(staging.path(), &final_directory).map_err(|error| error.to_string())?;
    super::refresh();
    Ok(format!("Disc imported to {}", final_directory.display()))
}
