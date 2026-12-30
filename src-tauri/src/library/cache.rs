use std::{fs, path::Path};

use super::Game;
use crate::{config::write_atomic, error::Result};

/// A missing or damaged cache is not an error: it is rebuilt from the client.
pub fn read(path: &Path) -> Option<Vec<Game>> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

pub fn write(path: &Path, games: &[Game]) -> Result<()> {
    write_atomic(path, &serde_json::to_vec_pretty(games)?)
}
