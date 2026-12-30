use super::EpicClient;
use crate::{
    error::{Error, Result},
    library::Game,
};

/// Offline client that serves a bundled list of fictional games.
pub struct MockEpicClient;

impl EpicClient for MockEpicClient {
    fn fetch_library(&self) -> Result<Vec<Game>> {
        Ok(serde_json::from_str(include_str!("mock_library.json"))?)
    }

    fn launch(&self, game: &Game) -> Result<()> {
        Err(Error::NotSupported(format!(
            "«{}» пока нельзя запустить: клиент Epic Games ещё не подключён",
            game.title
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_library_is_valid() {
        let games = MockEpicClient.fetch_library().unwrap();
        assert!((8..=10).contains(&games.len()));
    }
}
