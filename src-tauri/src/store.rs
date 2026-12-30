//! Epic's store. Epic closes its catalogue to programs, so the website itself
//! is shown, inside the main window and next to the interface of the app.
//!
//! The website has no access to Tauri commands: the capability file lists only
//! the app's own web view. Its cookies are kept apart from those of the app,
//! so that signing out can delete them.

use std::{fs, io::ErrorKind, path::PathBuf, thread, time::Duration};

use serde::{Deserialize, Serialize};
use tauri::{
    webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder},
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Rect, Url, Webview, WebviewUrl,
};

use crate::{
    error::{Error, Result},
    language::{tr, Language},
};

const LABEL: &str = "epic-store";
const HOST: &str = "store.epicgames.com";
/// Signs in to the website with a one-time code, as Epic's launcher does.
const EXCHANGE_PATH: &str = "/id/exchange";
/// How long the website may take to accept the code.
const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(12);

/// A page of the website.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StorePage {
    Home,
    Giveaways,
    Sale,
    New,
    FreeToPlay,
    Search { text: String },
}

impl StorePage {
    pub fn url(&self) -> Url {
        let (path, query): (&str, &[(&str, &str)]) = match self {
            Self::Home => ("", &[]),
            Self::Giveaways => ("free-games", &[]),
            Self::Sale => ("sales-and-specials", &[]),
            Self::New => (
                "browse",
                &[
                    ("sortBy", "releaseDate"),
                    ("sortDir", "DESC"),
                    ("category", "Game"),
                ],
            ),
            Self::FreeToPlay => ("collection/top-free-to-play", &[]),
            Self::Search { text } => ("browse", &[("q", text.trim())]),
        };
        let mut url: Url = format!("https://{HOST}/{path}")
            .parse()
            .expect("the address of the store is valid");
        let lang = match Language::current() {
            Language::Ru => "ru",
            Language::En => "en-US",
        };
        url.query_pairs_mut()
            .append_pair("lang", lang)
            .extend_pairs(query);
        url
    }
}

/// Place inside the window, in CSS pixels.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Bounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl From<Bounds> for Rect {
    fn from(bounds: Bounds) -> Self {
        Self {
            position: LogicalPosition::new(bounds.x, bounds.y).into(),
            size: LogicalSize::new(bounds.width, bounds.height).into(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoreAction {
    Back,
    Forward,
    Reload,
}

/// Sent as the event `store` when a page starts and finishes loading.
#[derive(Clone, Serialize)]
struct Progress {
    host: String,
    loading: bool,
}

/// Shows the store at this place. The first time it is opened with the
/// account of the app, for which `code` asks Epic for a one-time code.
/// Must not be called on the main thread, which has to draw the page.
pub fn show(app: &AppHandle, bounds: Bounds, code: impl FnOnce() -> Result<String>) -> Result<()> {
    if let Some(webview) = app.get_webview(LABEL) {
        webview.set_bounds(bounds.into())?;
        webview.show()?;
        return Ok(());
    }
    // Without a code the store still works, the user can sign in there.
    let url = match code() {
        Ok(code) => sign_in_url(&code),
        Err(_) => StorePage::Home.url(),
    };
    let window = app.get_window("main").ok_or_else(|| {
        Error::NotSupported(tr!("Окно уже закрыто", "The window is already closed"))
    })?;
    let Bounds {
        x,
        y,
        width,
        height,
    } = bounds;
    window.add_child(
        builder(app, url)?,
        LogicalPosition::new(x, y),
        LogicalSize::new(width, height),
    )?;
    Ok(())
}

fn builder(app: &AppHandle, url: Url) -> Result<WebviewBuilder<tauri::Wry>> {
    let handle = app.clone();
    Ok(WebviewBuilder::new(LABEL, WebviewUrl::External(url))
        .data_directory(data_dir(app)?)
        // Links that would start the official launcher do nothing.
        .on_navigation(|url| matches!(url.scheme(), "https" | "about" | "blob" | "data"))
        .on_new_window(move |url, _| {
            if url.host_str() != Some(HOST) {
                // Signing in and paying through other services opens pop-ups.
                return NewWindowResponse::Allow;
            }
            let handle = handle.clone();
            // The web view cannot be used while it waits for this answer.
            thread::spawn(move || {
                if let Some(webview) = handle.get_webview(LABEL) {
                    let _ = webview.navigate(url);
                }
            });
            NewWindowResponse::Deny
        })
        .on_download(|_, _| false)
        .on_page_load(|webview, payload| {
            let loading = payload.event() == PageLoadEvent::Started;
            let _ = webview.emit_to(
                "main",
                "store",
                Progress {
                    host: payload.url().host_str().unwrap_or_default().to_owned(),
                    loading,
                },
            );
            if !loading && payload.url().path() == EXCHANGE_PATH {
                leave_failed_sign_in(webview);
            }
        }))
}

/// Epic shows only an error if it does not accept the code.
fn leave_failed_sign_in(webview: Webview) {
    thread::spawn(move || {
        thread::sleep(EXCHANGE_TIMEOUT);
        if webview.url().is_ok_and(|url| url.path() == EXCHANGE_PATH) {
            let _ = webview.navigate(StorePage::Home.url());
        }
    });
}

fn sign_in_url(code: &str) -> Url {
    let mut url: Url = format!("https://www.epicgames.com{EXCHANGE_PATH}")
        .parse()
        .expect("the address is valid");
    url.query_pairs_mut()
        .append_pair("exchangeCode", code)
        .append_pair("redirectUrl", StorePage::Home.url().as_str());
    url
}

/// The page stays as it is, but a trailer must not go on playing.
pub fn hide(app: &AppHandle) -> Result<()> {
    if let Some(webview) = app.get_webview(LABEL) {
        webview.eval("document.querySelectorAll('video, audio').forEach((m) => m.pause())")?;
        webview.hide()?;
    }
    Ok(())
}

pub fn open(app: &AppHandle, page: &StorePage) -> Result<()> {
    if let Some(webview) = app.get_webview(LABEL) {
        webview.navigate(page.url())?;
    }
    Ok(())
}

pub fn act(app: &AppHandle, action: StoreAction) -> Result<()> {
    if let Some(webview) = app.get_webview(LABEL) {
        match action {
            StoreAction::Back => webview.eval("history.back()")?,
            StoreAction::Forward => webview.eval("history.forward()")?,
            StoreAction::Reload => webview.reload()?,
        }
    }
    Ok(())
}

/// Closes the store and signs out of the website.
pub fn forget(app: &AppHandle) -> Result<()> {
    if let Some(webview) = app.get_webview(LABEL) {
        webview.close()?;
    }
    let dir = data_dir(app)?;
    // The browser needs a moment to let go of its files.
    for _ in 0..50 {
        match fs::remove_dir_all(&dir) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                thread::sleep(Duration::from_millis(100));
            }
            _ => return Ok(()),
        }
    }
    Ok(fs::remove_dir_all(dir)?)
}

fn data_dir(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_local_data_dir()?.join("store-browser"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_addresses() {
        let text = " fir & oak ".to_owned();
        assert_eq!(
            StorePage::Search { text }.url().as_str(),
            "https://store.epicgames.com/browse?lang=ru&q=fir+%26+oak"
        );
        assert_eq!(
            sign_in_url("abc").as_str(),
            "https://www.epicgames.com/id/exchange?exchangeCode=abc&redirectUrl=https%3A%2F%2Fstore.epicgames.com%2F%3Flang%3Dru"
        );
    }
}
