//! Games that are running right now.

use std::{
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
        }))
    }

    pub fn playing(&self) -> Vec<String> {
        self.lock().clone()
    }

    /// Files of a running game must not be changed.
    pub fn check_closed(&self, id: &str) -> Result<()> {
        if self.lock().iter().any(|playing| playing == id) {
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
        let wait_for_exit = self.0.library.launch(id)?;
        self.change(|playing| playing.push(id.to_owned()));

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

    fn lock(&self) -> MutexGuard<'_, Vec<String>> {
        self.0.playing.lock().unwrap_or_else(|e| e.into_inner())
    }
}
