//! Games that are running right now.

use std::{
    collections::HashSet,
    sync::{Arc, Mutex, MutexGuard},
    thread,
};

use serde::Serialize;

use crate::{
    error::{Error, Result},
    language::tr,
    library::Library,
    saves::{Saves, SyncResult},
};

pub enum Event {
    /// Ids of the running games.
    Playing(Vec<String>),
    Synced(AfterGame),
}

/// How syncing the saves went after a game was closed.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AfterGame {
    game_id: String,
    result: Option<SyncResult>,
    error: Option<String>,
}

#[derive(Clone)]
pub struct Sessions(Arc<Shared>);

struct Shared {
    library: Arc<Library>,
    saves: Saves,
    notify: Box<dyn Fn(Event) + Send + Sync>,
    playing: Mutex<Vec<String>>,
    /// Starting takes a few seconds, enough to press the button again.
    starting: Mutex<HashSet<String>>,
}

impl Sessions {
    pub fn new(
        library: Arc<Library>,
        saves: Saves,
        notify: impl Fn(Event) + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(Shared {
            library,
            saves,
            notify: Box::new(notify),
            playing: Mutex::default(),
            starting: Mutex::default(),
        }))
    }

    pub fn playing(&self) -> Vec<String> {
        self.lock().clone()
    }

    /// Files of a running game must not be changed.
    pub fn check_closed(&self, id: &str) -> Result<()> {
        if self.starting().contains(id) || self.lock().iter().any(|playing| playing == id) {
            return Err(Error::NotSupported(tr!(
                "Сначала закройте игру",
                "Close the game first"
            )));
        }
        Ok(())
    }

    pub fn saves(&self) -> &Saves {
        &self.0.saves
    }

    /// Returns once the game has started. With `sync_after` its saves are
    /// sent to the cloud when it is closed.
    pub fn launch(&self, id: &str, sync_after: bool) -> Result<()> {
        self.check_closed(id)?;
        let sync_after = sync_after && self.0.library.game(id)?.cloud_saves;
        if !self.starting().insert(id.to_owned()) {
            return Err(Error::NotSupported(tr!(
                "Игра уже запускается",
                "The game is already starting"
            )));
        }
        let launched = self.0.library.launch(id);
        if launched.is_ok() {
            self.change(|playing| playing.push(id.to_owned()));
        }
        self.starting().remove(id);
        let wait_for_exit = launched?;

        let sessions = self.clone();
        let id = id.to_owned();
        thread::spawn(move || {
            wait_for_exit();
            // Until the sync is over the game counts as running, so it
            // cannot be started or removed in the middle of it.
            let result = sync_after.then(|| sessions.0.saves.sync(&id, None));
            sessions.change(|playing| playing.retain(|other| *other != id));
            if let Some(result) = result {
                let (result, error) = match result {
                    Ok(result) => (Some(result), None),
                    Err(error) => (None, Some(error.to_string())),
                };
                (sessions.0.notify)(Event::Synced(AfterGame {
                    game_id: id,
                    result,
                    error,
                }));
            }
        });
        Ok(())
    }

    fn change(&self, change: impl FnOnce(&mut Vec<String>)) {
        let mut playing = self.lock();
        change(&mut playing);
        (self.0.notify)(Event::Playing(playing.clone()));
    }

    fn starting(&self) -> MutexGuard<'_, HashSet<String>> {
        self.0.starting.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock(&self) -> MutexGuard<'_, Vec<String>> {
        self.0.playing.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use std::{sync::atomic::Ordering, time::Duration};

    use super::*;
    use crate::api::MockEpicClient;

    #[test]
    fn a_game_starts_once() {
        let dir = tempfile::tempdir().unwrap();
        let client = Arc::new(MockEpicClient::default());
        client.hold.store(true, Ordering::Relaxed);
        let library = Arc::new(Library::new(client.clone(), dir.path().join("cache.json")));
        let id = library.refresh().unwrap()[1].id.clone();
        let saves = Saves::new(library.clone(), dir.path().join("saves"));
        let sessions = Sessions::new(library, saves, |_| {});

        let first = {
            let (sessions, id) = (sessions.clone(), id.clone());
            thread::spawn(move || sessions.launch(&id, false))
        };
        while sessions.starting().is_empty() {
            thread::sleep(Duration::from_millis(2));
        }
        assert!(sessions.launch(&id, false).is_err());
        assert!(sessions.check_closed(&id).is_err());
        client.hold.store(false, Ordering::Relaxed);
        first.join().unwrap().unwrap();
        while !sessions.playing().is_empty() {
            thread::sleep(Duration::from_millis(2));
        }
        sessions.launch(&id, false).unwrap();
    }
}
