//! The queue of games being installed or updated, one at a time.
//!
//! It is stored on disk, so closing the launcher only interrupts a download.

use std::{
    fs, io,
    path::{Component, Path, PathBuf},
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
    language::tr,
    library::{Dlc, Game, InstallStatus, Library},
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
    /// Id of a game or an add-on.
    pub game_id: String,
    /// For an add-on, the game it belongs to.
    #[serde(default)]
    pub base_id: Option<String>,
    pub stage: Stage,
    pub update: bool,
    /// From 0 to 1, also across interruptions.
    pub progress: f64,
    pub total_mb: Option<f64>,
    pub speed_mb: Option<f64>,
    pub eta_seconds: Option<u64>,
    pub error: Option<String>,
    folder: PathBuf,
    /// The download has created the folder, so cancelling may delete it.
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

impl Download {
    fn new(game_id: String, base_id: Option<String>, update: bool, folder: PathBuf) -> Self {
        Self {
            game_id,
            // Known only when the download starts: until then anything could
            // appear in the folder.
            owns_folder: false,
            base_id,
            stage: Stage::Queued,
            update,
            progress: 0.0,
            total_mb: None,
            speed_mb: None,
            eta_seconds: None,
            error: None,
            folder,
        }
    }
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

    /// Installs a game into a folder inside `games_dir`, or updates it
    /// together with its add-ons. An add-on goes into the folder of its game.
    pub fn start(&self, id: &str, games_dir: &Path) -> Result<()> {
        let wanted = match self.0.library.dlc(id) {
            Some((game, dlc)) => vec![plan_dlc(game, dlc)?],
            None => {
                let game = self.0.library.game(id)?;
                let folder = self.folder_for(&game, games_dir);
                plan_game(game, folder)?
            }
        };

        let mut state = self.lock();
        if state.item(id).is_some() {
            drop(state);
            return self.resume(id);
        }
        if state.running.as_ref().is_some_and(|run| run.game_id == id) {
            return Err(Error::NotSupported(tr!(
                "Прошлая загрузка ещё отменяется, попробуйте через несколько секунд",
                "The previous download is still being cancelled, try again in a few seconds"
            )));
        }
        for download in wanted {
            if state.item(&download.game_id).is_none() {
                state.items.push(download);
            }
        }
        self.changed(&state)?;
        drop(state);
        self.run_next();
        Ok(())
    }

    /// Two games may ask for a folder with the same name. Sharing it would mix
    /// their files, and removing one would damage the other.
    fn folder_for(&self, game: &Game, games_dir: &Path) -> PathBuf {
        if let Some(folder) = &game.install_path {
            return folder.clone();
        }
        let name = if game.folder_name.is_empty() {
            &game.id
        } else {
            &game.folder_name
        };
        let folder = games_dir.join(name);
        // Most systems ignore the case of file names.
        let same = |other: &Path| {
            other.to_string_lossy().to_lowercase() == folder.to_string_lossy().to_lowercase()
        };
        let taken = self
            .0
            .library
            .games()
            .iter()
            .filter(|other| other.id != game.id)
            .any(|other| other.install_path.as_deref().is_some_and(same))
            || self
                .lock()
                .items
                .iter()
                .any(|item| item.game_id != game.id && same(&item.folder));
        if taken {
            games_dir.join(format!("{name} {}", game.id))
        } else {
            folder
        }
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

    fn pause_all(&self) -> Result<()> {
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
            return Err(Error::NotSupported(tr!(
                "Игра уже скачана и настраивается, подождите",
                "The game is downloaded and is being set up, please wait"
            )));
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
        let game = match self.0.library.dlc(id) {
            Some((game, _)) => game,
            None => self.0.library.game(id)?,
        };
        if game.external {
            return Err(Error::NotSupported(tr!(
                "Эту игру установил Epic Games Launcher, удаляйте её и дополнения там",
                "Epic Games Launcher installed this game, uninstall it and its add-ons there"
            )));
        }
        {
            let mut state = self.lock();
            // legendary changes its list of games from one process at a time.
            if state.running.is_some() || state.blocked {
                return Err(Error::NotSupported(tr!(
                    "Сначала поставьте загрузку на паузу",
                    "Pause the download first"
                )));
            }
            state.blocked = true;
            // Removing a game removes its add-ons as well.
            state
                .items
                .retain(|item| item.game_id != id && item.base_id.as_deref() != Some(id));
            self.changed(&state)?;
        }
        let result = self.0.library.client().uninstall(id);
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
        // Later the folder has files of this download in it.
        if item.total_mb.is_none() && item.base_id.is_none() && !item.update {
            item.owns_folder |= is_free(&item.folder);
        }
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

    fn run(&self, mut item: Download, stop: &AtomicBool) {
        let id = &item.game_id;
        let mut total_mb = item.total_mb;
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
                        total_mb = item.total_mb;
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
            item.total_mb = total_mb;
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

    /// Pauses everything and waits until nothing is running.
    pub fn halt(&self) -> Result<()> {
        self.pause_all()?;
        self.wait_until_idle();
        Ok(())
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
        self.wait_until_idle();
    }

    /// Gives up after some time: installers of a game cannot be interrupted.
    fn wait_until_idle(&self) {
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
        let client = self.0.library.client();
        client.discard_progress(&item.game_id);
        if let Some(base_id) = &item.base_id {
            // The size is unknown until something may have been written.
            if item.total_mb.is_some() && item.folder.exists() {
                for file in client.dlc_files(&item.game_id, base_id)? {
                    remove_inside(&item.folder, &file);
                }
            }
            return Ok(());
        }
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

fn plan_game(game: Game, folder: PathBuf) -> Result<Vec<Download>> {
    if let Some(store) = &game.store {
        return Err(Error::NotSupported(tr!(
            "Эту игру устанавливает другой лаунчер: {store}",
            "Another launcher installs this game: {store}"
        )));
    }
    let update = game.status == InstallStatus::Installed;
    if update && !game.update_available {
        return Err(Error::NotSupported(tr!(
            "Игра уже установлена",
            "The game is already installed"
        )));
    }
    let mut downloads = vec![Download::new(game.id.clone(), None, update, folder.clone())];
    // An add-on of an older version may not work with the updated game.
    for dlc in game.dlcs.into_iter().filter(|dlc| dlc.update_available) {
        downloads.push(Download::new(
            dlc.id,
            Some(game.id.clone()),
            true,
            folder.clone(),
        ));
    }
    Ok(downloads)
}

fn plan_dlc(game: Game, dlc: Dlc) -> Result<Download> {
    let refuse = |reason: String| Err(Error::NotSupported(reason));
    if game.external {
        return refuse(tr!(
            "Эту игру установил Epic Games Launcher, дополнения ставьте там",
            "Epic Games Launcher installed this game, install add-ons there"
        ));
    }
    if !dlc.installable {
        return refuse(tr!(
            "Это дополнение не нужно устанавливать отдельно",
            "This add-on doesn’t need a separate install"
        ));
    }
    let Some(folder) = game.install_path else {
        return refuse(tr!(
            "Сначала установите саму игру",
            "Install the game first"
        ));
    };
    let update = dlc.status == InstallStatus::Installed;
    if update && !dlc.update_available {
        return refuse(tr!(
            "Дополнение уже установлено",
            "The add-on is already installed"
        ));
    }
    Ok(Download::new(dlc.id, Some(game.id), update, folder))
}

/// Missing or empty, so that everything in it will come from the download.
fn is_free(folder: &Path) -> bool {
    match fs::read_dir(folder) {
        Ok(mut entries) => entries.next().is_none(),
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    }
}

/// Deletes a file and the folders that become empty. The names come from
/// Epic's servers, so ones that lead out of the folder are ignored.
fn remove_inside(folder: &Path, file: &Path) {
    if !file
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return;
    }
    let _ = fs::remove_file(folder.join(file));
    for parent in file.ancestors().skip(1) {
        // Fails for a folder that still has something in it.
        if parent.as_os_str().is_empty() || fs::remove_dir(folder.join(parent)).is_err() {
            break;
        }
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
    use crate::api::{MockEpicClient, MOCK_DLC};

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
    fn games_never_share_a_folder() {
        let test = setup(true);
        let games = test.downloads.0.library.games();
        let mut first = games[0].clone();
        let mut second = games[1].clone();
        first.folder_name = "Fir".into();
        second.folder_name = "FIR".into();
        let dir = test.games_dir();
        let folder = test.downloads.folder_for(&first, &dir);
        assert_eq!(folder, dir.join("Fir"));
        let queued = plan_game(first.clone(), folder.clone()).unwrap();
        test.downloads.lock().items.extend(queued);
        assert_eq!(
            test.downloads.folder_for(&second, &dir),
            dir.join(format!("FIR {}", second.id))
        );
        assert_eq!(test.downloads.folder_for(&first, &dir), folder);
    }

    #[test]
    fn files_that_appear_while_waiting_are_kept() {
        let test = setup(true);
        let first = test.start(0);
        let second = test.start(1);
        wait("downloading", || {
            stage(&test.downloads, first) == Some(Stage::Downloading)
        });
        let folder = test.games_dir().join(second);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("save.dat"), "mine").unwrap();
        // Cancelled before it has started.
        test.downloads.cancel(second).unwrap();
        assert!(folder.join("save.dat").exists());

        let second = test.start(1);
        test.downloads.cancel(first).unwrap();
        wait("the second game", || {
            stage(&test.downloads, second) == Some(Stage::Downloading)
        });
        test.downloads.cancel(second).unwrap();
        test.idle();
        assert!(folder.join("save.dat").exists());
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
    fn add_ons_go_into_the_folder_of_the_game() {
        let test = setup(false);
        *test.client.dlc_version.lock().unwrap() = "1".to_owned();
        test.downloads.0.library.refresh().unwrap();
        let start = |id: &str| test.downloads.start(id, &test.games_dir());
        let done = || {
            wait("empty queue", || test.downloads.list().is_empty());
            test.idle();
        };
        let dlc = || test.downloads.0.library.dlc(MOCK_DLC).unwrap().1;
        let folder = test.games_dir().join(&test.ids[0]);
        fs::create_dir_all(test.games_dir()).unwrap();
        let outside = test.games_dir().join("outside.txt");
        fs::write(&outside, "mine").unwrap();

        assert!(start(MOCK_DLC).is_err(), "the game is not installed");
        test.start(0);
        done();

        // Cancelling leaves the files of the game alone.
        test.client.hold.store(true, Ordering::Relaxed);
        start(MOCK_DLC).unwrap();
        wait("downloading", || {
            stage(&test.downloads, MOCK_DLC) == Some(Stage::Downloading)
        });
        test.downloads.cancel(MOCK_DLC).unwrap();
        test.idle();
        assert!(!folder.join("dlc.pak").exists());
        assert!(folder.join("game.pak").exists() && outside.exists());

        test.client.hold.store(false, Ordering::Relaxed);
        start(MOCK_DLC).unwrap();
        done();
        assert_eq!(dlc().status, InstallStatus::Installed);
        assert!(folder.join("dlc.pak").exists() && !dlc().update_available);

        // An update of the game brings the add-on along.
        *test.client.dlc_version.lock().unwrap() = "2".to_owned();
        test.downloads.0.library.refresh().unwrap();
        assert!(dlc().update_available);
        test.client.hold.store(true, Ordering::Relaxed);
        start(&test.ids[0]).unwrap();
        let queue = test.downloads.list();
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[1].base_id.as_ref(), Some(&test.ids[0]));
        assert!(queue[1].update);
        test.client.hold.store(false, Ordering::Relaxed);
        done();

        test.downloads.uninstall(MOCK_DLC).unwrap();
        assert_eq!(dlc().status, InstallStatus::NotInstalled);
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
