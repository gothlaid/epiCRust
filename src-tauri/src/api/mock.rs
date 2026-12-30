use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::{Duration, UNIX_EPOCH},
};

use super::{
    CloudSave, EpicClient, GameSize, InstallOutcome, InstallStep, Installation, SaveSide,
    SaveState, WaitForExit,
};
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
    pub save_folder: Mutex<PathBuf>,
    /// Contents and time of the only save file.
    pub cloud_save: Mutex<Option<(String, u64)>>,
    pub other_account: Mutex<bool>,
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
        let mut games: Vec<Game> = serde_json::from_str(include_str!("mock_library.json"))?;
        games[0].cloud_saves = true;
        Ok(games)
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

    fn launch(&self, _id: &str) -> Result<WaitForExit> {
        Ok(Box::new(|| {}))
    }

    fn check_saves(&self, _id: &str) -> Result<SaveState> {
        let folder = self.save_folder.lock().unwrap().clone();
        let cloud = match *self.cloud_save.lock().unwrap() {
            Some((_, time)) => CloudSave::At(time),
            None => CloudSave::Missing,
        };
        let account = self.other_account.lock().unwrap().to_string();
        Ok(SaveState {
            account,
            folder,
            cloud,
        })
    }

    /// Like legendary, deletes the local save before it can fail.
    fn transfer_saves(&self, _id: &str, from: SaveSide) -> Result<()> {
        let path = self.save_folder.lock().unwrap().join("slot/1.sav");
        let mut cloud = self.cloud_save.lock().unwrap();
        if from == SaveSide::Local {
            let time = fs::metadata(&path)?.modified()?;
            let time = time.duration_since(UNIX_EPOCH).unwrap().as_secs();
            *cloud = Some((fs::read_to_string(path)?, time));
            return Ok(());
        }
        fs::remove_file(&path)?;
        if self.fail.load(Ordering::Relaxed) {
            return Err(Error::Epic("mock failure".to_owned()));
        }
        let (text, time) = cloud.as_ref().unwrap();
        fs::write(&path, text)?;
        let file = fs::File::options().write(true).open(path)?;
        file.set_modified(UNIX_EPOCH + Duration::from_secs(*time))?;
        Ok(())
    }
}
