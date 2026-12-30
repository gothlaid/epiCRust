//! Epic's store website in a window of its own.
//!
//! Like the sign-in page it has no access to Tauri commands. Its cookies are
//! kept apart from those of the app, so that signing out can delete them.

use std::{fs, io::ErrorKind, path::PathBuf, thread, time::Duration};

use tauri::{
    webview::{NewWindowResponse, PageLoadEvent},
    AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder,
};

use crate::error::Result;

const LABEL: &str = "epic-store";
const TITLE: &str = "Магазин Epic Games";

/// Must not be called on the main thread, which has to draw the window.
pub fn open(app: &AppHandle, url: Url) -> Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.navigate(url)?;
        window.unminimize()?;
        window.set_focus()?;
        return Ok(());
    }
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External(url))
        .title(TITLE)
        .inner_size(1200.0, 820.0)
        .min_inner_size(480.0, 480.0)
        .center()
        .data_directory(data_dir(app)?)
        // Links that would start the official launcher do nothing.
        .on_navigation(|url| matches!(url.scheme(), "https" | "about" | "blob" | "data"))
        // Signing in and paying through other services opens pop-ups.
        .on_new_window(|_, _| NewWindowResponse::Allow)
        .on_download(|_, _| false)
        // There is no address bar, so the title tells whose page it is.
        .on_page_load(|window, payload| {
            if payload.event() == PageLoadEvent::Finished {
                let host = payload.url().host_str().unwrap_or_default();
                let _ = window.set_title(&format!("{TITLE} ({host})"));
            }
        })
        .build()?;
    Ok(())
}

/// Closes the window and signs out of the website.
pub fn forget(app: &AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.destroy()?;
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
