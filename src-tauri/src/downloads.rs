//! The queue of games being installed or updated, one at a time.
//!
//! It is stored on disk, so closing the launcher only interrupts a download.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard,
    },
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

use crate::{
    api::{InstallOutcome, InstallStep},
    config::write_atomic,
    error::{Error, Result},
    library::{InstallStatus, Library},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Queued,
    /// legendary asks Epic what has to be downloaded.
    Preparing,
    Downloading,
    /// Runs the installers that came with the game. Cannot be interrupted.
    Finishing,
    Paused,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub game_id: String,
    pub stage: Stage,
    pub update: bool,
    /// From 0 to 1, also across interruptions.
    pub progress: f64,
    pub total_mb: Option<f64>,
    pub speed_mb: Option<f64>,
    pub eta_seconds: Option<u64>,
    pub error: Option<String>,
    folder: PathBuf,
    /// The folder did not exist before, so cancelling may delete it.
    owns_folder: bool,
}

pub enum Event {
    Changed(Vec<Download>),
    /// A game was installed, updated or removed.
    LibraryChanged,
}

#[derive(Clone)]
pub struct Downloads(Arc<Shared>);

struct Shared {
    library: Arc<Library>,
    path: PathBuf,
    notify: Box<dyn Fn(Event) + Send + Sync>,
    state: Mutex<State>,
}

struct State {
    items: Vec<Download>,
    running: Option<Running>,
    /// Set while a game is being removed and when the app closes.
    blocked: bool,
}

struct Running {
    game_id: String,
    stop: Arc<AtomicBool>,
}

impl State {
    fn item(&mut self, id: &str) -> Option<&mut Download> {
        self.items.iter_mut().find(|item| item.game_id == id)
    }

    fn stop(&self, id: &str) {
        if let Some(running) = self.running.as_ref().filter(|run| run.game_id == id) {
            running.stop.store(true, Ordering::Relaxed);
        }
    }
}

impl Downloads {
    pub fn open(
        library: Arc<Library>,
        path: PathBuf,
        notify: impl Fn(Event) + Send + Sync + 'static,
    ) -> Self {
        // A damaged file only loses the queue: installing a game again
        // continues from the files that are already there.
        let mut items: Vec<Download> = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        for item in &mut items {
            if !matches!(item.stage, Stage::Paused | Stage::Failed) {
                item.stage = Stage::Queued;
            }
            item.speed_mb = None;
            item.eta_seconds = None;
        }
        Self(Arc::new(Shared {
            library,
            path,
            notify: Box::new(notify),
            state: Mutex::new(State {
                items,
                running: None,
                blocked: false,
            }),
        }))
    }

    pub fn list(&self) -> Vec<Download> {
        self.lock().items.clone()
    }

    /// Installs a game into a folder inside `games_dir`, or updates it.
    pub fn start(&self, id: &str, games_dir: &Path) -> Result<()> {
        let game = self.0.library.game(id)?;
        if let Some(store) = &game.store {
            return Err(Error::NotSupported(format!(
                "Эту игру устанавливает другой лаунчер: {store}"
            )));
        }
        let update = game.status == InstallStatus::Installed;
        if update && !game.update_available {
            return Err(Error::NotSupported("Игра уже установлена".to_owned()));
        }

        let mut state = self.lock();
        if state.item(id).is_some() {
            drop(state);
            return self.resume(id);
        }
        if state.running.as_ref().is_some_and(|run| run.game_id == id) {
            return Err(Error::NotSupported(
                "Прошлая загрузка ещё отменяется, попробуйте через несколько секунд".to_owned(),
            ));
        }
        let folder = game.install_path.unwrap_or_else(|| {
            games_dir.join(if game.folder_name.is_empty() {
                &game.id
            } else {
                &game.folder_name
            })
        });
        let owns_folder = !update && !folder.exists();
        state.items.push(Download {
            game_id: game.id,
            stage: Stage::Queued,
            update,
            progress: 0.0,
            total_mb: None,
            speed_mb: None,
            eta_seconds: None,
            error: None,
            folder,
            owns_folder,
        });
        self.changed(&state)?;
        drop(state);
        self.run_next();
        Ok(())
    }

    pub fn resume(&self, id: &str) -> Result<()> {
        let mut state = self.lock();
        if let Some(item) = state.item(id) {
            if matches!(item.stage, Stage::Paused | Stage::Failed) {
                item.stage = Stage::Queued;
                item.error = None;
                self.changed(&state)?;
            }
        }
        drop(state);
        self.run_next();
        Ok(())
    }

    pub fn pause(&self, id: &str) -> Result<()> {
        self.pause_where(|item| item.game_id == id)
    }

    pub fn pause_all(&self) -> Result<()> {
        self.pause_where(|_| true)
    }

    fn pause_where(&self, matches: impl Fn(&Download) -> bool) -> Result<()> {
        let mut state = self.lock();
        let mut paused = Vec::new();
        for item in state.items.iter_mut().filter(|item| matches(item)) {
            if !matches!(item.stage, Stage::Finishing | Stage::Failed) {
                set_idle(item, Stage::Paused);
                paused.push(item.game_id.clone());
            }
        }
        for id in paused {
            state.stop(&id);
        }
        self.changed(&state)
    }

    /// Removes a download together with the files it has created.
    pub fn cancel(&self, id: &str) -> Result<()> {
        let mut state = self.lock();
        let Some(index) = state.items.iter().position(|item| item.game_id == id) else {
            return Ok(());
        };
        if state.items[index].stage == Stage::Finishing {
            return Err(Error::NotSupported(
                "Игра уже скачана и настраивается, подождите".to_owned(),
            ));
        }
        let item = state.items.remove(index);
        state.stop(id);
        let running = state.running.as_ref().is_some_and(|run| run.game_id == id);
        self.changed(&state)?;
        drop(state);
        if !running {
            self.clean_up(&item)?;
        }
        Ok(())
    }

    pub fn uninstall(&self, id: &str) -> Result<()> {
        let game = self.0.library.game(id)?;
        if game.external {
            return Err(Error::NotSupported(
                "Эту игру установил Epic Games Launcher, удалите её там".to_owned(),
            ));
        }
        {
            let mut state = self.lock();
            // legendary changes its list of games from one process at a time.
            if state.running.is_some() || state.blocked {
                return Err(Error::NotSupported(
                    "Сначала поставьте загрузку на паузу".to_owned(),
                ));
            }
            state.blocked = true;
            state.items.retain(|item| item.game_id != id);
            self.changed(&state)?;
        }
        let result = self.0.library.client().uninstall(&game.id);
        self.lock().blocked = false;
        (self.0.notify)(Event::LibraryChanged);
        self.run_next();
        result
    }

    /// Starts the first game in the queue unless one is already running.
    pub fn run_next(&self) {
        let mut state = self.lock();
        if state.blocked || state.running.is_some() || self.0.library.client().account().is_none() {
            return;
        }
        let Some(item) = state
            .items
            .iter_mut()
            .find(|item| item.stage == Stage::Queued)
        else {
            return;
        };
        item.stage = Stage::Preparing;
        let item = item.clone();
        let stop = Arc::new(AtomicBool::new(false));
        state.running = Some(Running {
            game_id: item.game_id.clone(),
            stop: stop.clone(),
        });
        // Nothing is lost if saving fails here, the item is already stored.
        let _ = self.changed(&state);
        drop(state);
        let downloads = self.clone();
        thread::spawn(move || downloads.run(item, &stop));
    }

    fn run(&self, item: Download, stop: &AtomicBool) {
        let id = &item.game_id;
        // Part of the game that earlier runs have already downloaded.
        let mut done_before = 0.0;
        let result = self
            .0
            .library
            .client()
            .install(id, &item.folder, stop, &mut |step| {
                let mut state = self.lock();
                let Some(item) = state.item(id) else { return };
                if !matches!(item.stage, Stage::Preparing | Stage::Downloading) {
                    return;
                }
                match step {
                    InstallStep::Size(left) => {
                        let total = item.total_mb.unwrap_or(left).max(left);
                        item.total_mb = Some(total);
                        done_before = if total > 0.0 { 1.0 - left / total } else { 0.0 };
                        item.progress = done_before;
                        item.stage = Stage::Downloading;
                        let _ = self.changed(&state);
                    }
                    InstallStep::Progress {
                        fraction,
                        eta_seconds,
                    } => {
                        item.progress = done_before + fraction * (1.0 - done_before);
                        // The first estimates are always zero.
                        item.eta_seconds = (fraction > 0.0).then_some(eta_seconds);
                    }
                    // The last line of each report, so it is shown once.
                    InstallStep::Speed(mb) => {
                        item.speed_mb = Some(mb);
                        (self.0.notify)(Event::Changed(state.items.clone()));
                    }
                    InstallStep::Finishing => {
                        item.progress = 1.0;
                        set_idle(item, Stage::Finishing);
                        (self.0.notify)(Event::Changed(state.items.clone()));
                    }
                }
            });

        let mut state = self.lock();
        let cancelled = state.item(id).is_none();
        let installed = matches!(result, Ok(InstallOutcome::Installed));
        match result {
            Ok(InstallOutcome::Installed) => state.items.retain(|item| item.game_id != *id),
            Ok(InstallOutcome::Stopped) => {}
            Err(error) => {
                if let Some(item) = state.item(id) {
                    set_idle(item, Stage::Failed);
                    item.error = Some(error.to_string());
                }
            }
        }
        if cancelled && !installed {
            // Still marked as running, so the same game cannot start again
            // while its folder is being deleted.
            drop(state);
            let _ = self.clean_up(&item);
            state = self.lock();
        }
        state.running = None;
        let _ = self.changed(&state);
        drop(state);
        if installed {
            (self.0.notify)(Event::LibraryChanged);
        }
        self.run_next();
    }

    /// Interrupts the download when the app closes. It continues next time.
    pub fn shut_down(&self) {
        {
            let mut state = self.lock();
            state.blocked = true;
            if let Some(running) = &state.running {
                running.stop.store(true, Ordering::Relaxed);
            }
            let _ = self.changed(&state);
        }
        let deadline = Instant::now() + Duration::from_secs(7);
        while self.lock().running.is_some() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn clean_up(&self, item: &Download) -> Result<()> {
        if item.update {
            // The game stays half updated; the next update completes it.
            return Ok(());
        }
        self.0.library.client().discard_progress(&item.game_id);
        if item.owns_folder && item.folder.exists() {
            fs::remove_dir_all(&item.folder)?;
        }
        Ok(())
    }

    /// Stores the queue and tells the interface about it.
    fn changed(&self, state: &State) -> Result<()> {
        (self.0.notify)(Event::Changed(state.items.clone()));
        write_atomic(&self.0.path, &serde_json::to_vec_pretty(&state.items)?)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn set_idle(item: &mut Download, stage: Stage) {
    item.stage = stage;
    item.speed_mb = None;
    item.eta_seconds = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::MockEpicClient;

    struct Setup {
        dir: tempfile::TempDir,
        downloads: Downloads,
        client: Arc<MockEpicClient>,
        ids: Vec<String>,
    }

    fn setup(hold: bool) -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let client = Arc::new(MockEpicClient::default());
        client.hold.store(hold, Ordering::Relaxed);
        let library = Library::new(client.clone(), dir.path().join("cache.json"));
        let ids = library.refresh().unwrap();
        let downloads = Downloads::open(Arc::new(library), dir.path().join("queue.json"), |_| {});
        Setup {
            dir,
            downloads,
            client,
            ids: ids.into_iter().map(|game| game.id).collect(),
        }
    }

    fn wait(what: &str, condition: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !condition() {
            assert!(Instant::now() < deadline, "timed out: {what}");
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn stage(downloads: &Downloads, id: &str) -> Option<Stage> {
        let list = downloads.list();
        list.iter()
            .find(|item| item.game_id == id)
            .map(|item| item.stage)
    }

    impl Setup {
        fn games_dir(&self) -> PathBuf {
            self.dir.path().join("games")
        }

        fn start(&self, index: usize) -> &str {
            let id = &self.ids[index];
            self.downloads.start(id, &self.games_dir()).unwrap();
            id
        }

        fn idle(&self) {
            wait("idle", || self.downloads.lock().running.is_none());
        }
    }

    #[test]
    fn installs_one_game_after_another() {
        let test = setup(true);
        let first = test.start(0);
        let second = test.start(1);
        wait("downloading", || {
            stage(&test.downloads, first) == Some(Stage::Downloading)
        });
        assert_eq!(stage(&test.downloads, second), Some(Stage::Queued));
        assert!(test.downloads.uninstall(first).is_err());

        test.client.hold.store(false, Ordering::Relaxed);
        wait("empty queue", || test.downloads.list().is_empty());
        test.idle();
        let game = test.downloads.0.library.game(second).unwrap();
        assert_eq!(game.status, InstallStatus::Installed);
        assert!(test.downloads.start(second, &test.games_dir()).is_err());

        test.downloads.uninstall(second).unwrap();
        let game = test.downloads.0.library.game(second).unwrap();
        assert_eq!(game.status, InstallStatus::NotInstalled);
    }

    #[test]
    fn pausing_lets_the_next_game_run() {
        let test = setup(true);
        let first = test.start(0);
        let second = test.start(1);
        wait("downloading", || {
            stage(&test.downloads, first) == Some(Stage::Downloading)
        });
        test.downloads.pause(first).unwrap();
        wait("the second game", || {
            stage(&test.downloads, second) == Some(Stage::Downloading)
        });
        assert_eq!(stage(&test.downloads, first), Some(Stage::Paused));

        test.downloads.resume(first).unwrap();
        test.client.hold.store(false, Ordering::Relaxed);
        wait("empty queue", || test.downloads.list().is_empty());
        test.idle();
    }

    #[test]
    fn cancelling_deletes_only_its_own_folder() {
        let test = setup(true);
        let folder = test.games_dir().join(&test.ids[0]);
        let first = test.start(0);
        wait("downloading", || {
            stage(&test.downloads, first) == Some(Stage::Downloading)
        });
        test.downloads.cancel(first).unwrap();
        test.idle();
        assert!(!folder.exists());
        assert!(test.games_dir().exists());

        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("save.dat"), "mine").unwrap();
        let first = test.start(0);
        wait("downloading", || {
            stage(&test.downloads, first) == Some(Stage::Downloading)
        });
        test.downloads.cancel(first).unwrap();
        test.idle();
        assert!(folder.join("save.dat").exists());
    }

    #[test]
    fn a_failure_can_be_retried() {
        let test = setup(false);
        test.client.fail.store(true, Ordering::Relaxed);
        let id = test.start(0);
        wait("failure", || {
            stage(&test.downloads, id) == Some(Stage::Failed)
        });
        test.idle();
        assert!(test.downloads.list()[0].error.is_some());

        test.client.fail.store(false, Ordering::Relaxed);
        test.downloads.resume(id).unwrap();
        wait("empty queue", || test.downloads.list().is_empty());
        test.idle();
    }

    #[test]
    fn continues_after_a_restart() {
        let test = setup(true);
        let first = test.start(0);
        let second = test.start(1);
        test.downloads.pause(second).unwrap();
        wait("downloading", || {
            stage(&test.downloads, first) == Some(Stage::Downloading)
        });
        test.downloads.shut_down();
        assert!(test.downloads.lock().running.is_none());

        let library = test.downloads.0.library.clone();
        let reopened = Downloads::open(library, test.dir.path().join("queue.json"), |_| {});
        assert_eq!(stage(&reopened, first), Some(Stage::Queued));
        assert_eq!(stage(&reopened, second), Some(Stage::Paused));
        assert_eq!(reopened.list()[0].progress, 0.5);
        test.client.hold.store(false, Ordering::Relaxed);
        reopened.run_next();
        wait("only the paused game", || reopened.list().len() == 1);
        wait("idle", || reopened.lock().running.is_none());
    }
}
