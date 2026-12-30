use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::Duration,
};

use super::{EpicClient, GameSize, InstallOutcome, InstallStep, Installation};
use crate::{
    error::{Error, Result},
    library::Game,
};

/// Serves the fictional games that the browser version of the UI also uses.
#[derive(Default)]
pub struct MockEpicClient {
    installed: Mutex<HashMap<String, PathBuf>>,
    /// While set, an install writes its first file and then waits.
    pub hold: AtomicBool,
    pub fail: AtomicBool,
}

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

    fn installed(&self) -> HashMap<String, Installation> {
        let games = self.installed.lock().unwrap();
        games
            .iter()
            .map(|(id, path)| {
                let installation = Installation {
                    path: path.clone(),
                    size_mb: 100,
                    version: "1".to_owned(),
                    external: false,
                };
                (id.clone(), installation)
            })
            .collect()
    }

    fn size(&self, _id: &str) -> Result<GameSize> {
        Ok(GameSize {
            download_mb: 50,
            disk_mb: 100,
        })
    }

    fn install(
        &self,
        id: &str,
        folder: &Path,
        stop: &AtomicBool,
        report: &mut dyn FnMut(InstallStep),
    ) -> Result<InstallOutcome> {
        fs::create_dir_all(folder)?;
        fs::write(folder.join("game.pak"), "data")?;
        report(InstallStep::Size(100.0));
        report(InstallStep::Progress {
            fraction: 0.5,
            eta_seconds: 1,
        });
        if self.fail.load(Ordering::Relaxed) {
            return Err(Error::Epic("mock failure".to_owned()));
        }
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ok(InstallOutcome::Stopped);
            }
            if !self.hold.load(Ordering::Relaxed) {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        report(InstallStep::Finishing);
        self.installed
            .lock()
            .unwrap()
            .insert(id.to_owned(), folder.to_owned());
        Ok(InstallOutcome::Installed)
    }

    fn discard_progress(&self, _id: &str) {}

    fn uninstall(&self, id: &str) -> Result<()> {
        self.installed.lock().unwrap().remove(id);
        Ok(())
    }

    fn launch(&self, _id: &str) -> Result<()> {
        Ok(())
    }
}
