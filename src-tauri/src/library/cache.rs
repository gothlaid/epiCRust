use std::{fs, io::ErrorKind, path::Path};

use super::Game;
use crate::{config::write_atomic, error::Result};

/// A missing or damaged cache is not an error: the next refresh rebuilds it.
pub fn read(path: &Path) -> Option<Vec<Game>> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

pub fn write(path: &Path, games: &[Game]) -> Result<()> {
    write_atomic(path, &serde_json::to_vec_pretty(games)?)
}

pub fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}
