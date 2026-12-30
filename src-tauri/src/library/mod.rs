//! The user's games: data types and the local cache.

mod cache;

use std::path::PathBuf;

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
    /// Known only for installed games.
    pub size_mb: Option<u32>,
    /// Epic's game list does not include it.
    pub playtime_minutes: Option<u32>,
    pub status: InstallStatus,
    /// An https URL, or a path inside the frontend bundle.
    pub cover: Option<String>,
    pub description: String,
}

pub struct Library {
    client: Box<dyn EpicClient>,
    cache_path: PathBuf,
}

impl Library {
    pub fn new(client: Box<dyn EpicClient>, cache_path: PathBuf) -> Self {
        Self { client, cache_path }
    }

    pub fn account(&self) -> Option<String> {
        self.client.account()
    }

    pub fn login(&self, code: &str) -> Result<String> {
        self.client.login(code)
    }

    /// Also forgets the games, which belong to the account.
    pub fn logout(&self) -> Result<()> {
        self.client.logout()?;
        cache::remove(&self.cache_path)
    }

    /// Games from the last refresh, without network access.
    pub fn cached(&self) -> Vec<Game> {
        cache::read(&self.cache_path).unwrap_or_default()
    }

    /// Asks Epic for the current list. The cache survives a failure.
    pub fn refresh(&self) -> Result<Vec<Game>> {
        let games = self.client.fetch_library()?;
        cache::write(&self.cache_path, &games)?;
        Ok(games)
    }

    pub fn launch(&self, id: &str) -> Result<()> {
        let game = self
            .cached()
            .into_iter()
            .find(|game| game.id == id)
            .ok_or_else(|| Error::GameNotFound(id.to_owned()))?;
        self.client.launch(&game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::MockEpicClient;

    struct OfflineClient;

    impl EpicClient for OfflineClient {
        fn account(&self) -> Option<String> {
            None
        }

        fn login(&self, _code: &str) -> Result<String> {
            Err(Error::Epic("offline".into()))
        }

        fn logout(&self) -> Result<()> {
            Ok(())
        }

        fn fetch_library(&self) -> Result<Vec<Game>> {
            Err(Error::Epic("offline".into()))
        }

        fn launch(&self, _game: &Game) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn games_stay_available_offline_until_logout() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data").join("library-cache.json");

        let library = Library::new(Box::new(MockEpicClient), path.clone());
        assert!(library.cached().is_empty());
        let games = library.refresh().unwrap();

        let offline = Library::new(Box::new(OfflineClient), path);
        assert!(offline.refresh().is_err());
        assert_eq!(offline.cached(), games);
        offline.launch(&games[0].id).unwrap();

        offline.logout().unwrap();
        assert!(offline.cached().is_empty());
        offline.logout().unwrap();
    }

    #[test]
    fn unknown_game_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(Box::new(MockEpicClient), dir.path().join("cache.json"));
        assert!(matches!(
            library.launch("missing"),
            Err(Error::GameNotFound(_))
        ));
    }
}
