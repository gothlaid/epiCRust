//! The user's games: data types and the local cache.

mod cache;

use std::{path::PathBuf, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::{
    api::{EpicClient, GameSize, Installation, Partner, WaitForExit},
    error::{Error, Result},
    language::tr,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallStatus {
    Installed,
    #[default]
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
    #[serde(default)]
    pub install_path: Option<PathBuf>,
    /// Installed by the official launcher, which has to update and remove it.
    #[serde(default)]
    pub external: bool,
    #[serde(default)]
    pub update_available: bool,
    /// The newest version, which may differ from the installed one.
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub cloud_saves: bool,
    /// The launcher of another company that installs the game instead.
    #[serde(default)]
    pub store: Option<String>,
    /// Name of the folder to install to; empty in a cache from an older version.
    #[serde(default)]
    pub folder_name: String,
    /// An https URL, or a path inside the frontend bundle.
    pub cover: Option<String>,
    pub description: String,
    /// Add-ons owned by the account.
    #[serde(default)]
    pub dlcs: Vec<Dlc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dlc {
    pub id: String,
    pub title: String,
    /// Otherwise it is a part of the game and there is nothing to download.
    pub installable: bool,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub status: InstallStatus,
    #[serde(default)]
    pub size_mb: Option<u32>,
    #[serde(default)]
    pub update_available: bool,
}

pub struct Library {
    client: Arc<dyn EpicClient>,
    cache_path: PathBuf,
}

impl Library {
    pub fn new(client: Arc<dyn EpicClient>, cache_path: PathBuf) -> Self {
        Self { client, cache_path }
    }

    pub fn client(&self) -> &dyn EpicClient {
        self.client.as_ref()
    }

    /// Also forgets the games, which belong to the account.
    pub fn logout(&self) -> Result<()> {
        self.client.logout()?;
        cache::remove(&self.cache_path)
    }

    /// Games from the last refresh, without network access. What is
    /// installed is always up to date.
    pub fn games(&self) -> Vec<Game> {
        self.with_status(cache::read(&self.cache_path).unwrap_or_default())
    }

    /// Asks Epic for the current list. The cache survives a failure.
    pub fn refresh(&self) -> Result<Vec<Game>> {
        let account = self.client.account();
        let games = self.client.fetch_library()?;
        // This takes a while, and the games belong to the account.
        if self.client.account() != account {
            return Err(Error::Epic(tr!(
                "аккаунт сменился, обновите библиотеку ещё раз",
                "the account has changed, refresh the library again"
            )));
        }
        cache::write(&self.cache_path, &games)?;
        Ok(self.with_status(games))
    }

    pub fn game(&self, id: &str) -> Result<Game> {
        self.games()
            .into_iter()
            .find(|game| game.id == id)
            .ok_or_else(|| Error::GameNotFound(id.to_owned()))
    }

    /// An add-on and the game it belongs to.
    pub fn dlc(&self, id: &str) -> Option<(Game, Dlc)> {
        self.games().into_iter().find_map(|game| {
            let dlc = game.dlcs.iter().find(|dlc| dlc.id == id)?.clone();
            Some((game, dlc))
        })
    }

    /// The game whose folder a game or an add-on is installed to.
    pub fn base_id(&self, id: &str) -> String {
        self.dlc(id)
            .map_or_else(|| id.to_owned(), |(game, _)| game.id)
    }

    pub fn size(&self, id: &str) -> Result<GameSize> {
        match self.dlc(id) {
            Some((_, dlc)) => self.client.size(&dlc.id),
            None => self.client.size(&self.game(id)?.id),
        }
    }

    pub fn launch(&self, id: &str) -> Result<WaitForExit> {
        self.client.launch(&self.game(id)?.id)
    }

    /// The launcher that installs and starts this game instead of Epic.
    pub fn partner(&self, id: &str) -> Result<Partner> {
        let store = self.game(id)?.store;
        store
            .as_deref()
            .and_then(Partner::from_store)
            .ok_or_else(|| {
                Error::NotSupported(tr!(
                    "Эту игру нельзя открыть в другом лаунчере",
                    "This game can’t be opened in another launcher"
                ))
            })
    }

    fn with_status(&self, mut games: Vec<Game>) -> Vec<Game> {
        let mut installed = self.client.installed();
        for game in &mut games {
            let installation = installed.remove(&game.id);
            game.status = match installation {
                Some(_) => InstallStatus::Installed,
                None => InstallStatus::NotInstalled,
            };
            game.size_mb = installation.as_ref().map(|found| found.size_mb);
            game.external = installation.as_ref().is_some_and(|found| found.external);
            game.update_available = is_outdated(installation.as_ref(), game.version.as_ref());
            game.install_path = installation.map(|found| found.path);
            for dlc in &mut game.dlcs {
                // Add-ons live in the folder of the game and are gone with it.
                let installation = installed
                    .remove(&dlc.id)
                    .filter(|_| game.status == InstallStatus::Installed);
                dlc.status = match installation {
                    Some(_) => InstallStatus::Installed,
                    None => InstallStatus::NotInstalled,
                };
                dlc.size_mb = installation.as_ref().map(|found| found.size_mb);
                dlc.update_available =
                    !game.external && is_outdated(installation.as_ref(), dlc.version.as_ref());
            }
        }
        games
    }
}

fn is_outdated(installation: Option<&Installation>, newest: Option<&String>) -> bool {
    match (installation, newest) {
        (Some(found), Some(newest)) => !found.external && *newest != found.version,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, path::Path, sync::atomic::AtomicBool};

    use super::*;
    use crate::api::{
        Activation, InstallOutcome, InstallStep, MockEpicClient, SaveSide, SaveState,
    };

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

        fn web_login_code(&self) -> Result<String> {
            Err(Error::Epic("offline".into()))
        }

        fn fetch_library(&self) -> Result<Vec<Game>> {
            Err(Error::Epic("offline".into()))
        }

        fn installed(&self) -> HashMap<String, Installation> {
            HashMap::new()
        }

        fn size(&self, _id: &str) -> Result<GameSize> {
            Err(Error::Epic("offline".into()))
        }

        fn install(
            &self,
            _id: &str,
            _folder: &Path,
            _stop: &AtomicBool,
            _report: &mut dyn FnMut(InstallStep),
        ) -> Result<InstallOutcome> {
            Err(Error::Epic("offline".into()))
        }

        fn discard_progress(&self, _id: &str) {}

        fn dlc_files(&self, _id: &str, _game: &str) -> Result<Vec<PathBuf>> {
            Err(Error::Epic("offline".into()))
        }

        fn uninstall(&self, _id: &str) -> Result<()> {
            Ok(())
        }

        fn launch(&self, _id: &str) -> Result<WaitForExit> {
            Ok(Box::new(|| {}))
        }

        fn open_in_partner(&self, _id: &str, _partner: Partner) -> Result<()> {
            Err(Error::Epic("offline".into()))
        }

        fn activate_ubisoft(&self) -> Result<Activation> {
            Err(Error::Epic("offline".into()))
        }

        fn check_saves(&self, _id: &str) -> Result<SaveState> {
            Err(Error::Epic("offline".into()))
        }

        fn transfer_saves(&self, _id: &str, _from: SaveSide) -> Result<()> {
            Err(Error::Epic("offline".into()))
        }
    }

    #[test]
    fn games_stay_available_offline_until_logout() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data").join("library-cache.json");

        let library = Library::new(Arc::new(MockEpicClient::default()), path.clone());
        assert!(library.games().is_empty());
        let games = library.refresh().unwrap();

        let offline = Library::new(Arc::new(OfflineClient), path);
        assert!(offline.refresh().is_err());
        assert_eq!(offline.games(), games);
        offline.launch(&games[0].id).unwrap()();

        offline.logout().unwrap();
        assert!(offline.games().is_empty());
        offline.logout().unwrap();
    }

    #[test]
    fn games_loaded_during_logout_are_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let client = Arc::new(MockEpicClient::default());
        client
            .signs_out
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let library = Library::new(client, dir.path().join("cache.json"));
        assert!(library.refresh().is_err());
        assert!(library.games().is_empty());
    }

    #[test]
    fn unknown_game_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(
            Arc::new(MockEpicClient::default()),
            dir.path().join("cache.json"),
        );
        assert!(matches!(
            library.launch("missing"),
            Err(Error::GameNotFound(_))
        ));
    }
}
