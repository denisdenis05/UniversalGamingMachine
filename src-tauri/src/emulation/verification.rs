use super::{
    discovery::{Fingerprint, Game},
    jobs::Job,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    path::PathBuf,
};

const BUFFER_BYTES: usize = 1_048_576;
const RECORDS_NAME: &str = "gaming-console/media-checksums.json";
const MAXIMUM_RECORD_BYTES: u64 = 4_194_304;
const DIGEST_DOMAIN: &[u8] = b"gaming-console-media-v1\0";
#[derive(Serialize, Deserialize)]
struct Record {
    fingerprint: Fingerprint,
    digest: String,
    title: String,
}
fn records_path() -> Result<PathBuf, String> {
    dirs::data_dir()
        .filter(|directory| directory.is_absolute())
        .map(|directory| directory.join(RECORDS_NAME))
        .ok_or_else(|| "XDG_DATA_HOME must be absolute".into())
}
pub fn digest(paths: &[PathBuf], job: &Job) -> Result<String, String> {
    let total = paths
        .iter()
        .try_fold(0_u64, |total, path| -> Result<u64, String> {
            let metadata = std::fs::metadata(path).map_err(|error| error.to_string())?;
            if !metadata.is_file() {
                return Err(
                    "Verification supports regular file media, not game folders or devices".into(),
                );
            }
            total
                .checked_add(metadata.len())
                .ok_or_else(|| "Media size exceeds supported range".into())
        })?;
    let mut digest = Sha256::new();
    digest.update(DIGEST_DOMAIN);
    let mut buffer = vec![0; BUFFER_BYTES];
    let mut completed = 0;
    for path in paths {
        let mut file = std::fs::File::open(path).map_err(|error| error.to_string())?;
        digest.update(
            file.metadata()
                .map_err(|error| error.to_string())?
                .len()
                .to_le_bytes(),
        );
        loop {
            job.check()?;
            let count = file.read(&mut buffer).map_err(|error| error.to_string())?;
            if count == 0 {
                break;
            }
            digest.update(&buffer[..count]);
            completed += count as u64;
            job.progress(completed, Some(total), "Verifying media bytes…");
        }
    }
    Ok(format!("{:x}", digest.finalize()))
}
pub fn verify(game: &Game, job: &Job) -> Result<String, String> {
    let checksum = digest(&game.dependencies, job)?;
    if Fingerprint::read(&game.dependencies)? != game.fingerprint {
        return Err("Media changed while verifying; no checksum was saved".into());
    }
    job.check()?;
    let path = records_path()?;
    let mut records: BTreeMap<String, Record> = match std::fs::metadata(&path) {
        Ok(metadata) if metadata.len() > MAXIMUM_RECORD_BYTES => {
            return Err("Checksum records are too large".into())
        }
        Ok(_) => serde_json::from_slice(&std::fs::read(&path).map_err(|error| error.to_string())?)
            .map_err(|error| format!("Invalid checksum records: {error}"))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
        Err(error) => return Err(error.to_string()),
    };
    records.retain(|_, record| {
        !record.fingerprint.paths().is_empty()
            && Fingerprint::read(&record.fingerprint.paths())
                .is_ok_and(|fingerprint| fingerprint == record.fingerprint)
    });
    let duplicates = records
        .iter()
        .filter(|(identifier, record)| *identifier != &game.id && record.digest == checksum)
        .count();
    records.insert(
        game.id.clone(),
        Record {
            fingerprint: game.fingerprint.clone(),
            digest: checksum.clone(),
            title: game.title.clone(),
        },
    );
    let parent = path.parent().ok_or("Missing checksum directory")?;
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let mut temporary =
        tempfile::NamedTempFile::new_in(parent).map_err(|error| error.to_string())?;
    let encoded = serde_json::to_vec(&records).map_err(|error| error.to_string())?;
    if encoded.len() as u64 > MAXIMUM_RECORD_BYTES {
        return Err("Checksum record limit reached".into());
    }
    temporary
        .write_all(&encoded)
        .map_err(|error| error.to_string())?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|error| error.to_string())?;
    temporary.persist(path).map_err(|error| error.to_string())?;
    Ok(format!("Verified. SHA-256 set {checksum}. {duplicates} identical verified copies. Entries are retained."))
}
