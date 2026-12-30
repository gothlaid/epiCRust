//! Commands callable from the frontend. They only translate between the UI
//! and the modules that do the work.
//!
//! Commands that open a file dialog are async, which moves them off the main
//! thread: a blocking dialog there would freeze the app.

use std::path::PathBuf;

use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::{
    config::{Preferences, Profile, Settings, Theme},
    error::{Error, Result},
    library::{Game, InstallStatus},
    window, AppState,
};

#[tauri::command]
pub fn get_library(state: State<'_, AppState>) -> Result<Vec<Game>> {
    state.library.games()
}

#[tauri::command]
pub fn set_install_status(
    state: State<'_, AppState>,
    id: String,
    status: InstallStatus,
) -> Result<()> {
    state.library.set_status(&id, status)
}

#[tauri::command]
pub fn launch_game(state: State<'_, AppState>, id: String) -> Result<()> {
    state.library.launch(&id)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings> {
    state.config.settings()
}

#[tauri::command]
pub fn save_preferences(state: State<'_, AppState>, preferences: Preferences) -> Result<()> {
    state.config.save_preferences(&preferences)
}

#[tauri::command]
pub fn save_profile(state: State<'_, AppState>, profile: Profile) -> Result<()> {
    state.config.save_profile(&profile)
}

#[tauri::command]
pub fn set_window_glass(window: WebviewWindow, enabled: bool) -> Result<()> {
    window::set_glass(&window, enabled)
}

#[tauri::command]
pub fn save_theme(state: State<'_, AppState>, theme: Theme) -> Result<()> {
    state.config.save_theme(&theme)
}

#[tauri::command]
pub fn save_custom_css(state: State<'_, AppState>, css: String) -> Result<()> {
    state.config.save_custom_css(&css)
}

/// Returns `false` if the user closed the dialog.
#[tauri::command]
pub async fn export_theme(
    app: AppHandle,
    state: State<'_, AppState>,
    theme: Theme,
) -> Result<bool> {
    let target = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .set_file_name("epicrust-theme.json")
        .blocking_save_file();
    let Some(target) = to_path(target)? else {
        return Ok(false);
    };
    state.config.export_theme(theme, &target)?;
    Ok(true)
}

/// Returns `None` if the user closed the dialog.
#[tauri::command]
pub async fn import_theme(app: AppHandle, state: State<'_, AppState>) -> Result<Option<Theme>> {
    let source = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .blocking_pick_file();
    to_path(source)?
        .map(|path| state.config.import_theme(&path))
        .transpose()
}

/// Returns the stored file name, or `None` if the user closed the dialog.
#[tauri::command]
pub async fn pick_background(app: AppHandle, state: State<'_, AppState>) -> Result<Option<String>> {
    let source = app
        .dialog()
        .file()
        .add_filter(
            "PNG, JPEG, WebP, GIF",
            &["png", "jpg", "jpeg", "webp", "gif"],
        )
        .blocking_pick_file();
    to_path(source)?
        .map(|path| state.config.add_background(&path))
        .transpose()
}

fn to_path(selection: Option<FilePath>) -> Result<Option<PathBuf>> {
    selection
        .map(|file| {
            file.into_path()
                .map_err(|e| Error::NotSupported(e.to_string()))
        })
        .transpose()
}
