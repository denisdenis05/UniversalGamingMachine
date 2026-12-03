use cdrom_xa::cue::CueSheet;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

pub const IMPORT_STAGING_PREFIX: &str = ".gaming-import-";
const MAXIMUM_WBFS_PARTS: usize = 9;
const MAXIMUM_DISC_FILES: usize = 100;
const GDI_COLUMN_COUNT: usize = 6;
const GDI_FILENAME_COLUMN: usize = 4;
const MAXIMUM_MANIFEST_BYTES: u64 = 65_536;
const MAXIMUM_DIRECTORY_DEPTH: usize = 12;
const MAXIMUM_CANDIDATES: usize = 2_000;
pub(super) const PS3_MARKERS: &[&str] = &[
    "PS3_DISC.SFB",
    "PS3_GAME/PARAM.SFO",
    "PS3_GAME/USRDIR/EBOOT.BIN",
];

const CANDIDATE_EXTENSIONS: &[&str] = &[
    "iso", "bin", "img", "cue", "gdi", "m3u", "chd", "cso", "zso", "pbp", "gcm", "rvz", "wia",
    "wbfs", "gcz", "wud", "wux", "wua", "rpx", "xbe", "xex", "pkg", "vpk", "xci", "nsp", "nro",
    "nes", "fds", "sfc", "smc", "gb", "gbc", "gba", "z64", "v64", "n64", "ndd", "nds", "dsi",
    "3ds", "cci", "cxi", "cia", "smd", "md", "gen", "sms", "gg", "sg", "pce", "sgx", "ngp", "ngc",
    "ws", "wsc", "vb", "lnx", "a26", "a78", "col", "rom", "d64", "d81", "adf", "st", "stx", "tap",
    "tzx", "z80", "zip", "7z",
];

#[derive(Clone, Debug)]
pub struct Media {
    pub path: PathBuf,
    pub probe: PathBuf,
    pub playlist_probes: Vec<PathBuf>,
    pub dependencies: Vec<PathBuf>,
}
pub fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}
fn manifest(path: &Path) -> Result<String, String> {
    if std::fs::metadata(path)
        .map_err(|error| error.to_string())?
        .len()
        > MAXIMUM_MANIFEST_BYTES
    {
        return Err("Disc manifest is too large".into());
    }
    use std::io::Read;
    let mut contents = String::new();
    std::fs::File::open(path)
        .map_err(|error| error.to_string())?
        .take(MAXIMUM_MANIFEST_BYTES + 1)
        .read_to_string(&mut contents)
        .map_err(|error| error.to_string())?;
    if contents.len() as u64 > MAXIMUM_MANIFEST_BYTES {
        return Err("Disc manifest is too large".into());
    }
    Ok(contents)
}
fn reference(manifest: &Path, filename: &str, root: &Path) -> Result<PathBuf, String> {
    let relative = Path::new(filename);
    if relative.is_absolute()
        || filename.contains('\\')
        || relative
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err("Disc manifests must reference relative files within the import folder".into());
    }
    let path = manifest
        .parent()
        .ok_or("Missing media parent")?
        .join(relative);
    let canonical = path
        .canonicalize()
        .map_err(|_| format!("Disc track is missing: {filename}"))?;
    if !canonical.starts_with(root) || !canonical.is_file() {
        return Err("Disc reference leaves its approved media folder".into());
    }
    Ok(canonical)
}
pub fn inspect(path: &Path, root: &Path) -> Result<Media, String> {
    if path.is_dir() {
        if !PS3_MARKERS.iter().all(|marker| path.join(marker).is_file()) {
            return Err("Unsupported game folder layout".into());
        }
        let dependencies = PS3_MARKERS
            .iter()
            .map(|marker| reference(&path.join("folder-manifest"), marker, root))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(Media {
            path: path.into(),
            probe: path.into(),
            playlist_probes: Vec::new(),
            dependencies,
        });
    }
    let mut dependencies = Vec::new();
    let mut playlist_probes = Vec::new();
    let mut probe = path.to_path_buf();
    match extension(path).as_str() {
        "cue" => {
            let contents = manifest(path)?;
            if contents.lines().any(|line| {
                line.trim_start()
                    .to_ascii_uppercase()
                    .starts_with("CDTEXTFILE")
            }) {
                return Err("External CUE text files are not supported".into());
            }
            let sheet =
                CueSheet::parse(&contents).map_err(|error| format!("Invalid CUE: {error}"))?;
            for file in &sheet.files {
                dependencies.push(reference(path, &file.filename, root)?);
            }
            let (file, _) = sheet
                .first_data_track()
                .ok_or("CUE contains no supported data track")?;
            probe = reference(path, &file.filename, root)?;
        }
        "gdi" => {
            let contents = manifest(path)?;
            let mut lines = contents.lines();
            let count = lines
                .next()
                .and_then(|line| line.trim().parse::<usize>().ok())
                .ok_or("Invalid GDI track count")?;
            if count == 0 || count > MAXIMUM_DISC_FILES {
                return Err("Invalid GDI track count".into());
            }
            for line in lines.filter(|line| !line.trim().is_empty()) {
                let columns = shlex::split(line).ok_or("Invalid GDI quoting")?;
                if columns.len() != GDI_COLUMN_COUNT {
                    return Err("Invalid GDI track record".into());
                }
                dependencies.push(reference(path, &columns[GDI_FILENAME_COLUMN], root)?);
            }
            if dependencies.len() != count {
                return Err("GDI track count does not match files".into());
            }
        }
        "m3u" => {
            for line in manifest(path)?
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
            {
                let disc = reference(path, line, root)?;
                if matches!(extension(&disc).as_str(), "m3u" | "m3u8") {
                    return Err("Nested disc playlists are unsupported".into());
                }
                let nested = inspect(&disc, root)?;
                if dependencies.is_empty() {
                    probe = nested.probe.clone();
                }
                playlist_probes.push(nested.probe);
                dependencies.push(disc);
                dependencies.extend(nested.dependencies);
                if dependencies.len() > MAXIMUM_DISC_FILES {
                    return Err("Too many playlist files".into());
                }
            }
            if dependencies.is_empty() {
                return Err("Disc playlist is empty".into());
            }
        }
        "wbfs" => {
            let mut missing_part = false;
            for part in 1..=MAXIMUM_WBFS_PARTS {
                let filename = path.with_extension(format!("wbf{part}"));
                if filename.exists() {
                    if missing_part {
                        return Err("Split WBFS has a missing intermediate part".into());
                    }
                    let filename = filename
                        .file_name()
                        .and_then(|name| name.to_str())
                        .ok_or("Invalid WBFS filename")?;
                    dependencies.push(reference(path, filename, root)?);
                } else {
                    missing_part = true;
                }
            }
        }
        _ => {}
    }
    if dependencies.len() > MAXIMUM_DISC_FILES {
        return Err("Too many disc tracks".into());
    }
    Ok(Media {
        path: path.into(),
        probe,
        playlist_probes,
        dependencies,
    })
}
pub fn candidates(roots: &[PathBuf]) -> (Vec<(PathBuf, Result<Media, String>)>, Vec<String>) {
    let mut candidates = Vec::new();
    let mut diagnostics = Vec::new();
    let mut seen = HashSet::new();
    for configured_root in roots {
        let Ok(root) = configured_root.canonicalize() else {
            diagnostics.push(format!(
                "Import folder unavailable: {}",
                configured_root.display()
            ));
            continue;
        };
        let mut contents = WalkDir::new(&root)
            .follow_links(false)
            .max_depth(MAXIMUM_DIRECTORY_DEPTH)
            .into_iter();
        while let Some(entry) = contents.next() {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    diagnostics.push(error.to_string());
                    continue;
                }
            };
            if entry.file_type().is_dir()
                && entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(IMPORT_STAGING_PREFIX)
            {
                contents.skip_current_dir();
                continue;
            }
            if entry.file_type().is_dir()
                && PS3_MARKERS
                    .iter()
                    .all(|marker| entry.path().join(marker).is_file())
            {
                let path = entry.path().to_path_buf();
                if seen.insert(path.clone()) {
                    candidates.push((path.clone(), inspect(&path, &root)));
                }
                contents.skip_current_dir();
                continue;
            }
            if !entry.file_type().is_file()
                || !CANDIDATE_EXTENSIONS.contains(&extension(entry.path()).as_str())
            {
                continue;
            }
            let path = entry.path().to_path_buf();
            if !seen.insert(path.clone()) {
                continue;
            }
            candidates.push((path.clone(), inspect(&path, &root)));
            if candidates.len() >= MAXIMUM_CANDIDATES {
                diagnostics
                    .push("Import scan limited to 2000 candidates; narrow your folders".into());
                return (candidates, diagnostics);
            }
        }
    }
    let dependencies: HashSet<PathBuf> = candidates
        .iter()
        .filter_map(|(_, media)| media.as_ref().ok())
        .flat_map(|media| media.dependencies.iter().cloned())
        .collect();
    candidates.retain(|(path, _)| !dependencies.contains(path));
    candidates.sort_by(|(left, _), (right, _)| left.cmp(right));
    (candidates, diagnostics)
}
