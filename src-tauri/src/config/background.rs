use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use super::write_atomic;
use crate::{
    error::{Error, Result},
    language::tr,
};

const MAX_BYTES: u64 = 20 * 1024 * 1024;
const EXTENSIONS: [&str; 4] = ["png", "jpg", "webp", "gif"];

/// Only names created by [`save`] are accepted, so a theme cannot point
/// outside the backgrounds folder.
pub fn is_valid_name(name: &str) -> bool {
    let Some((stem, extension)) = name.split_once('.') else {
        return false;
    };
    EXTENSIONS.contains(&extension)
        && stem
            .strip_prefix("bg-")
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
}

/// Reads an image chosen by the user, checking the size before loading it.
pub fn read(path: &Path) -> Result<Vec<u8>> {
    check_size(fs::metadata(path)?.len())?;
    Ok(fs::read(path)?)
}

/// Stores an image and returns its file name.
pub fn save(dir: &Path, bytes: &[u8]) -> Result<String> {
    check_size(bytes.len() as u64)?;
    let extension = detect_extension(bytes).ok_or_else(|| {
        Error::InvalidImage(tr!(
            "поддерживаются форматы PNG, JPEG, WebP и GIF",
            "only PNG, JPEG, WebP and GIF are supported"
        ))
    })?;
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let name = format!("bg-{id}.{extension}");
    write_atomic(&dir.join(&name), bytes)?;
    Ok(name)
}

/// Deletes stored images other than `keep`. Files with foreign names stay.
pub fn prune(dir: &Path, keep: Option<&str>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if is_valid_name(name) && Some(name) != keep {
            // A leftover image is harmless; the next start tries again.
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn check_size(bytes: u64) -> Result<()> {
    if bytes > MAX_BYTES {
        return Err(Error::InvalidImage(tr!(
            "файл больше 20 МБ",
            "the file is larger than 20 MB"
        )));
    }
    Ok(())
}

fn detect_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("webp")
    } else if bytes.starts_with(b"GIF8") {
        Some("gif")
    } else {
        None
    }
}
