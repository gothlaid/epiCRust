use super::EpicClient;
use crate::{error::Result, library::Game};

/// Serves the fictional games that the browser version of the UI also uses.
pub struct MockEpicClient;

impl EpicClient for MockEpicClient {
    fn account(&self) -> Option<String> {
        Some("Mock".to_owned())
    }

    fn login(&self, _code: &str) -> Result<String> {
        Ok("Mock".to_owned())
    }

    fn logout(&self) -> Result<()> {
        Ok(())
    }

    fn fetch_library(&self) -> Result<Vec<Game>> {
        Ok(serde_json::from_str(include_str!("mock_library.json"))?)
    }

    fn launch(&self, _game: &Game) -> Result<()> {
        Ok(())
    }
}
