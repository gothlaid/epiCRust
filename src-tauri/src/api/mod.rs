//! Access to the Epic Games account.
//!
//! The rest of the app only knows the [`EpicClient`] trait. To add the real
//! integration, implement it on top of legendary (its CLI prints JSON for
//! `legendary list --json`) and swap the client in `lib.rs`.

mod mock;

pub use mock::MockEpicClient;

use crate::{error::Result, library::Game};

pub trait EpicClient: Send + Sync {
    /// Games owned by the account.
    fn fetch_library(&self) -> Result<Vec<Game>>;

    /// Starts an installed game.
    fn launch(&self, game: &Game) -> Result<()>;
}
