//! The user's games: data types, install statuses and the local cache.

mod cache;

use std::{path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};

use crate::{
    api::EpicClient,
    error::{Error, Result},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallStatus {
    Installed,
    NotInstalled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub title: String,
    pub developer: String,
    pub genres: Vec<String>,
    pub size_mb: u32,
    pub playtime_minutes: u32,
    pub status: InstallStatus,
    /// Path inside the frontend bundle or an https URL.
    pub cover: String,
    pub description: String,
}

pub struct Library {
    client: Box<dyn EpicClient>,
    cache_path: PathBuf,
    /// Serialises read-modify-write access to the cache file.
    lock: Mutex<()>,
}

impl Library {
    pub fn new(client: Box<dyn EpicClient>, cache_path: PathBuf) -> Self {
        Self {
            client,
            cache_path,
            lock: Mutex::new(()),
        }
    }

    /// Fetches the library and keeps locally known install statuses.
    /// Falls back to the cache when the client is unavailable.
    pub fn games(&self) -> Result<Vec<Game>> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.refresh()
    }

    pub fn set_status(&self, id: &str, status: InstallStatus) -> Result<()> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut games = self.refresh()?;
        let game = games
            .iter_mut()
            .find(|game| game.id == id)
            .ok_or_else(|| Error::GameNotFound(id.to_owned()))?;
        game.status = status;
        cache::write(&self.cache_path, &games)
    }

    pub fn launch(&self, id: &str) -> Result<()> {
        let game = self
            .games()?
            .into_iter()
            .find(|game| game.id == id)
            .ok_or_else(|| Error::GameNotFound(id.to_owned()))?;
        self.client.launch(&game)
    }

    fn refresh(&self) -> Result<Vec<Game>> {
        let cached = cache::read(&self.cache_path);
        let mut games = match self.client.fetch_library() {
            Ok(games) => games,
            Err(error) => return cached.ok_or(error),
        };
        for game in &mut games {
            let known = cached.iter().flatten().find(|known| known.id == game.id);
            if let Some(known) = known {
                game.status = known.status;
            }
        }
        if cached.as_ref() != Some(&games) {
            cache::write(&self.cache_path, &games)?;
        }
        Ok(games)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::MockEpicClient;

    struct OfflineClient;

    impl EpicClient for OfflineClient {
        fn fetch_library(&self) -> Result<Vec<Game>> {
            Err(Error::NotSupported("offline".into()))
        }

        fn launch(&self, _game: &Game) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn status_survives_restart_and_offline_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data").join("library.json");
        let status_of = |library: &Library| {
            let games = library.games().unwrap();
            games.iter().find(|g| g.id == "neon-ferry").unwrap().status
        };

        let library = Library::new(Box::new(MockEpicClient), path.clone());
        assert_eq!(status_of(&library), InstallStatus::NotInstalled);
        library
            .set_status("neon-ferry", InstallStatus::Installed)
            .unwrap();

        let restarted = Library::new(Box::new(MockEpicClient), path.clone());
        assert_eq!(status_of(&restarted), InstallStatus::Installed);

        let offline = Library::new(Box::new(OfflineClient), path);
        assert_eq!(status_of(&offline), InstallStatus::Installed);
    }

    #[test]
    fn unknown_game_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(Box::new(MockEpicClient), dir.path().join("library.json"));
        assert!(matches!(
            library.set_status("missing", InstallStatus::Installed),
            Err(Error::GameNotFound(_))
        ));
    }
}
