//! Access to the Epic Games account.
//!
//! The rest of the app only knows the [`EpicClient`] trait.

mod installed;
mod legendary;
#[cfg(test)]
mod mock;

pub use legendary::LegendaryClient;
#[cfg(test)]
pub use mock::MockEpicClient;

use crate::{error::Result, library::Game};

/// Epic's own page: after signing in it shows JSON with a one-time code.
/// The client id is the one of the official launcher, as used by legendary.
pub const LOGIN_URL: &str = "https://www.epicgames.com/id/login?redirectUrl=https%3A//www.epicgames.com/id/api/redirect%3FclientId%3D34a02cf8f4414e29b15921876da36f9a%26responseType%3Dcode";

pub trait EpicClient: Send + Sync {
    /// Name of the signed-in account.
    fn account(&self) -> Option<String>;

    /// Signs in with the text copied from [`LOGIN_URL`].
    fn login(&self, code: &str) -> Result<String>;

    fn logout(&self) -> Result<()>;

    /// Games owned by the account. May take a minute the first time.
    fn fetch_library(&self) -> Result<Vec<Game>>;

    /// Starts an installed game.
    fn launch(&self, game: &Game) -> Result<()>;
}
