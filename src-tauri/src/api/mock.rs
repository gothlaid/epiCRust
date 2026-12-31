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
    Activation, CloudSave, EpicClient, GameSize, InstallOutcome, InstallStep, Installation,
    Partner, SaveSide, SaveState, WaitForExit,
};
use crate::{
    error::{Error, Result},
    library::{Dlc, Game, InstallStatus},
};

/// Serves the fictional games that the browser version of the UI also uses.
#[derive(Default)]
pub struct MockEpicClient {
    installed: Mutex<HashMap<String, PathBuf>>,
    /// While set, an install writes its first file and then waits.
    pub hold: AtomicBool,
    /// Signs out while the list of games is being loaded.
    pub signs_out: AtomicBool,
    signed_out: AtomicBool,
    pub fail: AtomicBool,
    pub save_folder: Mutex<PathBuf>,
    /// Contents and time of the only save file.
    pub cloud_save: Mutex<Option<(String, u64)>>,
    pub other_account: Mutex<bool>,
    /// Newest version of the first game and its add-on; "1" gets installed.
    pub dlc_version: Mutex<String>,
}

/// Belongs to the first game.
pub const MOCK_DLC: &str = "mock-dlc";

impl EpicClient for MockEpicClient {
    fn account(&self) -> Option<String> {
        (!self.signed_out.load(Ordering::Relaxed)).then(|| "Mock".to_owned())
    }

    fn login(&self, _code: &str) -> Result<String> {
        Ok("Mock".to_owned())
    }

    fn logout(&self) -> Result<()> {
        Ok(())
    }

    fn web_login_code(&self) -> Result<String> {
        Ok("code".to_owned())
    }

    fn fetch_library(&self) -> Result<Vec<Game>> {
        if self.signs_out.load(Ordering::Relaxed) {
            self.signed_out.store(true, Ordering::Relaxed);
        }
        let mut games: Vec<Game> = serde_json::from_str(include_str!("mock_library.json"))?;
        games[0].cloud_saves = true;
        games[0].dlcs = vec![Dlc {
            id: MOCK_DLC.to_owned(),
            title: "Mock DLC".to_owned(),
            installable: true,
            version: Some(self.dlc_version.lock().unwrap().clone()),
            status: InstallStatus::NotInstalled,
            size_mb: None,
            update_available: false,
        }];
        games[0].version = games[0].dlcs[0].version.clone();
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
        let file = if id == MOCK_DLC {
            "dlc.pak"
        } else {
            "game.pak"
        };
        fs::write(folder.join(file), "data")?;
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

    fn dlc_files(&self, _id: &str, _game: &str) -> Result<Vec<PathBuf>> {
        Ok(vec!["dlc.pak".into(), "../outside.txt".into()])
    }

    fn uninstall(&self, id: &str) -> Result<()> {
        self.installed.lock().unwrap().remove(id);
        Ok(())
    }

    fn launch(&self, _id: &str) -> Result<WaitForExit> {
        while self.hold.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(5));
        }
        Ok(Box::new(|| {}))
    }

    fn open_in_partner(&self, _id: &str, _partner: Partner) -> Result<()> {
        Ok(())
    }

    fn activate_ubisoft(&self) -> Result<Activation> {
        Ok(Activation::Done)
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
