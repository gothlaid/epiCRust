//! Keeps saved games the same on this computer and in Epic's cloud.
//!
//! legendary only compares the dates of files and deletes the local ones
//! before downloading. So this module decides on its own what to transfer,
//! asks the user when both sides have changed, and makes a copy first.

use std::{
    collections::HashMap,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::{
    api::{CloudSave, SaveSide},
    config::write_atomic,
    error::{Error, Result},
    language::tr,
    library::Library,
};

/// legendary treats saves this close to each other as the same.
const SAME_SECONDS: u64 = 60;
const BACKUPS_KEPT: usize = 5;
/// More than any game saves. A larger folder is a wrong one.
const MAX_BYTES: u64 = 1_000_000_000;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SyncResult {
    /// There are no saves on either side yet.
    Empty,
    Same,
    Downloaded,
    Uploaded,
    /// Both sides have changed. Times are in seconds since 1970.
    #[serde(rename_all = "camelCase")]
    Conflict {
        local_time: u64,
        cloud_time: u64,
    },
}

/// The state both sides had after the last sync.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Synced {
    account: String,
    time: u64,
}

pub struct Saves {
    library: Arc<Library>,
    dir: PathBuf,
    /// One sync at a time.
    lock: Mutex<()>,
}

impl Saves {
    /// `dir` holds the copies and the times of the last sync.
    pub fn new(library: Arc<Library>, dir: PathBuf) -> Self {
        Self {
            library,
            dir,
            lock: Mutex::new(()),
        }
    }

    /// `keep` settles a conflict and has no effect without one.
    pub fn sync(&self, id: &str, keep: Option<SaveSide>) -> Result<SyncResult> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let game = self.library.game(id)?;
        if !game.cloud_saves {
            return Err(Error::NotSupported(tr!(
                "Игра не хранит сохранения в облаке Epic",
                "This game doesn’t keep its saves in Epic’s cloud"
            )));
        }
        let client = self.library.client();
        let state = client.check_saves(id)?;
        let mut synced = self.read_synced()?;
        if let Some(last) = synced.get(id) {
            // The folder on disk still belongs to the other account.
            if last.account != state.account {
                return Err(Error::NotSupported(
                    tr!("Сохранения на этом компьютере принадлежат другому аккаунту Epic, поэтому не синхронизируются", "The saves on this computer belong to another Epic account, so they are not synced"),
                ));
            }
        }

        let files = list_files(&state.folder)?;
        let local = files.iter().map(|file| file.time).max();
        let cloud = match state.cloud {
            CloudSave::Missing => None,
            CloudSave::SameAsLocal => local,
            CloudSave::At(time) => Some(time),
        };
        let last = synced.get(id).map(|last| last.time);
        let step = match (decide(local, cloud, last), keep) {
            (Step::Ask { .. }, Some(SaveSide::Local)) => Step::Upload,
            (Step::Ask { .. }, Some(SaveSide::Cloud)) => Step::Download,
            (step, _) => step,
        };
        let (result, time) = match step {
            Step::Nothing => match local {
                Some(time) => (SyncResult::Same, time),
                None => return Ok(SyncResult::Empty),
            },
            Step::Ask { local, cloud } => {
                return Ok(SyncResult::Conflict {
                    local_time: local,
                    cloud_time: cloud,
                })
            }
            Step::Upload => {
                client.transfer_saves(id, SaveSide::Local)?;
                (SyncResult::Uploaded, local.unwrap_or_default())
            }
            Step::Download => {
                let backup = self.back_up(id, &state.folder, &files)?;
                if let Err(error) = client.transfer_saves(id, SaveSide::Cloud) {
                    if let Some(backup) = backup {
                        copy_files(&backup, &state.folder, &files)?;
                    }
                    return Err(error);
                }
                (SyncResult::Downloaded, cloud.unwrap_or_default())
            }
        };
        let account = state.account;
        synced.insert(id.to_owned(), Synced { account, time });
        write_atomic(&self.synced_path(), &serde_json::to_vec_pretty(&synced)?)?;
        Ok(result)
    }

    fn synced_path(&self) -> PathBuf {
        self.dir.join("synced.json")
    }

    /// Without the times the next sync asks instead of guessing, so a missing
    /// or damaged file is not a problem.
    fn read_synced(&self) -> Result<HashMap<String, Synced>> {
        match fs::read(self.synced_path()) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(HashMap::new()),
            Err(error) => Err(error.into()),
        }
    }

    fn back_up(&self, id: &str, folder: &Path, files: &[SaveFile]) -> Result<Option<PathBuf>> {
        if files.is_empty() {
            return Ok(None);
        }
        let game_dir = self.dir.join("backups").join(id);
        let backup = game_dir.join(seconds(SystemTime::now()).to_string());
        copy_files(folder, &backup, files)?;

        let mut backups: Vec<PathBuf> = fs::read_dir(&game_dir)?
            .flatten()
            .map(|entry| entry.path())
            .collect();
        backups.sort();
        for old in backups.iter().rev().skip(BACKUPS_KEPT) {
            // An extra copy does no harm.
            let _ = fs::remove_dir_all(old);
        }
        Ok(Some(backup))
    }
}

#[derive(Debug, PartialEq)]
enum Step {
    Nothing,
    Upload,
    Download,
    Ask { local: u64, cloud: u64 },
}

/// Only transfers on its own when a single side has changed since the last
/// sync and is also the newer one.
fn decide(local: Option<u64>, cloud: Option<u64>, last: Option<u64>) -> Step {
    let (local, cloud) = match (local, cloud) {
        (None, None) => return Step::Nothing,
        (Some(_), None) => return Step::Upload,
        (None, Some(_)) => return Step::Download,
        (Some(local), Some(cloud)) => (local, cloud),
    };
    let same = |a: u64, b: u64| a.abs_diff(b) < SAME_SECONDS;
    if same(local, cloud) {
        return Step::Nothing;
    }
    match last {
        Some(last) if same(cloud, last) && local > cloud => Step::Upload,
        // The time of the last sync is a local one, so it has to match exactly:
        // even a save made a moment later must not be replaced. Some disks only
        // store even seconds.
        Some(last) if local.abs_diff(last) <= 2 && cloud > local => Step::Download,
        _ => Step::Ask { local, cloud },
    }
}

struct SaveFile {
    /// Relative to the folder with saves.
    path: PathBuf,
    time: u64,
}

fn list_files(folder: &Path) -> Result<Vec<SaveFile>> {
    let mut files = Vec::new();
    let mut bytes = 0;
    let mut folders = vec![PathBuf::new()];
    while let Some(relative) = folders.pop() {
        let entries = match fs::read_dir(folder.join(&relative)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            entries => entries?,
        };
        for entry in entries {
            let entry = entry?;
            let path = relative.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() {
                let metadata = entry.metadata()?;
                bytes += metadata.len();
                if bytes > MAX_BYTES {
                    return Err(Error::NotSupported(tr!(
                        "Папка сохранений слишком большая, синхронизация отключена: {}",
                        "The saves folder is too large, syncing is off: {}",
                        folder.display()
                    )));
                }
                files.push(SaveFile {
                    path,
                    time: seconds(metadata.modified()?),
                });
            }
        }
    }
    Ok(files)
}

fn copy_files(from: &Path, to: &Path, files: &[SaveFile]) -> Result<()> {
    for file in files {
        let target = to.join(&file.path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(from.join(&file.path), &target)?;
        // The time decides which save is newer. Not every system copies it.
        let time = UNIX_EPOCH + Duration::from_secs(file.time);
        if let Ok(copy) = File::options().write(true).open(&target) {
            let _ = copy.set_modified(time);
        }
    }
    Ok(())
}

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::MockEpicClient;

    #[test]
    fn asks_unless_one_side_has_clearly_moved_on() {
        let ask = |local, cloud| Step::Ask { local, cloud };
        assert_eq!(decide(None, None, None), Step::Nothing);
        assert_eq!(decide(Some(500), None, None), Step::Upload);
        assert_eq!(decide(None, Some(500), Some(400)), Step::Download);
        assert_eq!(decide(Some(500), Some(530), None), Step::Nothing);
        // Never synced here: a new game may have just overwritten its save.
        assert_eq!(decide(Some(900), Some(500), None), ask(900, 500));
        assert_eq!(decide(Some(900), Some(500), Some(500)), Step::Upload);
        assert_eq!(decide(Some(500), Some(900), Some(500)), Step::Download);
        assert_eq!(decide(Some(510), Some(900), Some(500)), ask(510, 900));
        assert_eq!(decide(Some(900), Some(800), Some(500)), ask(900, 800));
        assert_eq!(decide(Some(200), Some(500), Some(500)), ask(200, 500));
    }

    struct Setup {
        dir: tempfile::TempDir,
        client: Arc<MockEpicClient>,
        saves: Saves,
        id: String,
    }

    impl Setup {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let client = Arc::new(MockEpicClient::default());
            *client.save_folder.lock().unwrap() = dir.path().join("saves");
            let library = Library::new(client.clone(), dir.path().join("cache.json"));
            let id = library.refresh().unwrap()[0].id.clone();
            let saves = Saves::new(Arc::new(library), dir.path().join("sync"));
            Self {
                dir,
                client,
                saves,
                id,
            }
        }

        fn write(&self, text: &str, time: u64) {
            let path = self.dir.path().join("saves/slot/1.sav");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text).unwrap();
            let file = File::options().write(true).open(path).unwrap();
            file.set_modified(UNIX_EPOCH + Duration::from_secs(time))
                .unwrap();
        }

        fn read(&self) -> String {
            fs::read_to_string(self.dir.path().join("saves/slot/1.sav")).unwrap()
        }

        fn set_cloud(&self, text: &str, time: u64) {
            *self.client.cloud_save.lock().unwrap() = Some((text.to_owned(), time));
        }

        fn sync(&self, keep: Option<SaveSide>) -> SyncResult {
            self.saves.sync(&self.id, keep).unwrap()
        }

        fn backups(&self) -> Vec<PathBuf> {
            let dir = self.dir.path().join("sync/backups").join(&self.id);
            fs::read_dir(dir).map_or(Vec::new(), |entries| {
                entries.map(|entry| entry.unwrap().path()).collect()
            })
        }
    }

    #[test]
    fn follows_the_side_that_changed() {
        let test = Setup::new();
        assert_eq!(test.sync(None), SyncResult::Empty);
        test.write("one", 10_000);
        assert_eq!(test.sync(None), SyncResult::Uploaded);
        assert_eq!(test.sync(None), SyncResult::Same);
        test.write("two", 20_000);
        assert_eq!(test.sync(None), SyncResult::Uploaded);

        test.set_cloud("three", 30_000);
        assert_eq!(test.sync(None), SyncResult::Downloaded);
        assert_eq!(test.read(), "three");
        let backups = test.backups();
        assert_eq!(
            fs::read_to_string(backups[0].join("slot/1.sav")).unwrap(),
            "two"
        );
        assert_eq!(test.sync(None), SyncResult::Same);
    }

    #[test]
    fn a_conflict_changes_nothing_until_settled() {
        let test = Setup::new();
        test.write("here", 10_000);
        test.set_cloud("there", 20_000);
        let conflict = SyncResult::Conflict {
            local_time: 10_000,
            cloud_time: 20_000,
        };
        assert_eq!(test.sync(None), conflict);
        assert_eq!(test.read(), "here");
        assert_eq!(test.sync(Some(SaveSide::Cloud)), SyncResult::Downloaded);
        assert_eq!(test.read(), "there");

        test.write("here again", 30_000);
        test.set_cloud("there again", 40_000);
        assert_eq!(test.sync(Some(SaveSide::Local)), SyncResult::Uploaded);
        assert_eq!(test.read(), "here again");
    }

    #[test]
    fn a_failed_download_restores_the_saves() {
        let test = Setup::new();
        test.write("mine", 10_000);
        test.sync(None);
        test.set_cloud("newer", 20_000);
        test.client
            .fail
            .store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(test.saves.sync(&test.id, None).is_err());
        assert_eq!(test.read(), "mine");

        test.client
            .fail
            .store(false, std::sync::atomic::Ordering::Relaxed);
        // The time was restored too, so this is not a conflict.
        assert_eq!(test.sync(None), SyncResult::Downloaded);
    }

    #[test]
    fn saves_of_another_account_are_left_alone() {
        let test = Setup::new();
        test.write("mine", 10_000);
        test.sync(None);
        *test.client.other_account.lock().unwrap() = true;
        test.write("mine", 20_000);
        assert!(test.saves.sync(&test.id, None).is_err());
    }
}
