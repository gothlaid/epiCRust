//! Access to the Epic Games account.
//!
//! The rest of the app only knows the [`EpicClient`] trait.

mod install_log;
mod installed;
mod legendary;
#[cfg(test)]
mod mock;
mod partner;
mod process;
mod save_log;

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

pub use installed::Installation;
pub use legendary::LegendaryClient;
#[cfg(test)]
pub use mock::{MockEpicClient, MOCK_DLC};
pub use partner::{Activation, Partner};

use serde::{Deserialize, Serialize};

use crate::{error::Result, library::Game};

/// Epic's own page: after signing in it shows JSON with a one-time code.
/// The client id is the one of the official launcher, as used by legendary.
pub const LOGIN_URL: &str = "https://www.epicgames.com/id/login?redirectUrl=https%3A//www.epicgames.com/id/api/redirect%3FclientId%3D34a02cf8f4414e29b15921876da36f9a%26responseType%3Dcode";

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSize {
    pub download_mb: u32,
    pub disk_mb: u32,
}

/// Reported while a game is being installed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InstallStep {
    /// Megabytes left to download; less than the whole game when resuming.
    Size(f64),
    /// `fraction` is relative to that size.
    Progress { fraction: f64, eta_seconds: u64 },
    /// Megabytes per second.
    Speed(f64),
    /// Everything is downloaded, only the setup of the game is left.
    Finishing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallOutcome {
    Installed,
    /// Stopped on request; the next install continues from there.
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaveSide {
    /// This computer.
    Local,
    Cloud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudSave {
    Missing,
    /// As new as the newest local file.
    SameAsLocal,
    /// Made at this time, in seconds since 1970.
    At(u64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SaveState {
    /// Id of the account the cloud belongs to.
    pub account: String,
    pub folder: PathBuf,
    pub cloud: CloudSave,
}

/// Blocks until the game is closed.
pub type WaitForExit = Box<dyn FnOnce() + Send>;

pub trait EpicClient: Send + Sync {
    /// Name of the signed-in account.
    fn account(&self) -> Option<String>;

    /// Signs in with the text copied from [`LOGIN_URL`].
    fn login(&self, code: &str) -> Result<String>;

    fn logout(&self) -> Result<()>;

    /// A one-time code that signs in to Epic's website with this account.
    fn web_login_code(&self) -> Result<String>;

    /// Games owned by the account. May take a minute the first time.
    fn fetch_library(&self) -> Result<Vec<Game>>;

    /// Installed games by id. Fast and works offline.
    fn installed(&self) -> HashMap<String, Installation>;

    fn size(&self, id: &str) -> Result<GameSize>;

    /// Installs or updates a game and returns when that is over. `stop` may
    /// be set at any time from another thread.
    fn install(
        &self,
        id: &str,
        folder: &Path,
        stop: &AtomicBool,
        report: &mut dyn FnMut(InstallStep),
    ) -> Result<InstallOutcome>;

    /// Forgets how far an interrupted install got.
    fn discard_progress(&self, id: &str);

    /// Files that belong to an add-on and not to its game, relative to the
    /// folder of the game.
    fn dlc_files(&self, id: &str, game: &str) -> Result<Vec<PathBuf>>;

    /// Deletes the files of the game or add-on, but not others in the same folder.
    fn uninstall(&self, id: &str) -> Result<()>;

    /// Starts an installed game.
    fn launch(&self, id: &str) -> Result<WaitForExit>;

    /// Hands a game over to the launcher that installs and starts it.
    fn open_in_partner(&self, id: &str, partner: Partner) -> Result<()>;

    /// Adds all Ubisoft games of the account to the linked Ubisoft account.
    fn activate_ubisoft(&self) -> Result<Activation>;

    /// Compares the saves without changing any.
    fn check_saves(&self, id: &str) -> Result<SaveState>;

    /// Replaces the saves of the other side with the ones from this side.
    fn transfer_saves(&self, id: &str, from: SaveSide) -> Result<()>;
}
