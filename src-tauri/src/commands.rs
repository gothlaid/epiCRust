//! Commands callable from the frontend. They only translate between the UI
//! and the modules that do the work.
//!
//! Commands that open a file dialog or run legendary are async, which moves
//! them off the main thread: waiting there would freeze the app.

use std::path::PathBuf;

use tauri::{AppHandle, State, Window};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_opener::OpenerExt;

use crate::{
    api::{Activation, GameSize, SaveSide, LOGIN_URL},
    config::{Preferences, Profile, Settings, Theme},
    downloads::Download,
    error::{Error, Result},
    language::Language,
    library::Game,
    login_window,
    saves::SyncResult,
    store::{self, Bounds, StoreAction, StorePage},
    window, AppState,
};

/// Games from the last refresh, available at once and offline.
#[tauri::command]
pub fn get_library(state: State<'_, AppState>) -> Vec<Game> {
    state.library.games()
}

#[tauri::command(async)]
pub fn refresh_library(state: State<'_, AppState>) -> Result<Vec<Game>> {
    state.library.refresh()
}

/// Name of the signed-in Epic Games account.
#[tauri::command]
pub fn get_account(state: State<'_, AppState>) -> Option<String> {
    state.library.client().account()
}

/// Shows Epic's sign-in page in a window and waits for the one-time code.
/// Returns `None` if the user closed the window.
#[tauri::command(async)]
pub fn request_login_code(app: AppHandle) -> Result<Option<String>> {
    login_window::request_code(&app)
}

/// Opens the same page in the user's browser, where the code has to be copied
/// by hand.
#[tauri::command]
pub fn open_login_page(app: AppHandle) -> Result<()> {
    app.opener().open_url(LOGIN_URL, None::<&str>)?;
    Ok(())
}

/// Returns the account name.
#[tauri::command(async)]
pub fn login(state: State<'_, AppState>, code: String) -> Result<String> {
    let name = state.library.client().login(&code)?;
    state.downloads.run_next();
    Ok(name)
}

#[tauri::command(async)]
pub fn logout(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    // A running legendary could write the session back.
    state.downloads.halt()?;
    // First, so that a failure leaves the user signed in everywhere.
    store::forget(&app)?;
    state.library.logout()
}

#[tauri::command(async)]
pub fn launch_game(state: State<'_, AppState>, id: String) -> Result<()> {
    let sync_after = state.config.preferences()?.sync_saves;
    state.sessions.launch(&id, sync_after)
}

/// Hands the game over to EA App or Ubisoft Connect. Returns `false` if that
/// launcher is not installed.
#[tauri::command(async)]
pub fn open_in_partner(state: State<'_, AppState>, id: String) -> Result<bool> {
    let partner = state.library.partner(&id)?;
    if !partner.is_installed() {
        return Ok(false);
    }
    state.library.client().open_in_partner(&id, partner)?;
    Ok(true)
}

/// Opens the official page to download EA App or Ubisoft Connect.
#[tauri::command]
pub fn open_partner_page(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<()> {
    let page = state.library.partner(&id)?.download_page();
    app.opener().open_url(page, None::<&str>)?;
    Ok(())
}

/// Activates all Ubisoft games of the account.
#[tauri::command(async)]
pub fn activate_ubisoft(state: State<'_, AppState>) -> Result<Activation> {
    state.library.client().activate_ubisoft()
}

/// Ids of the games that are running.
#[tauri::command]
pub fn get_playing(state: State<'_, AppState>) -> Vec<String> {
    state.sessions.playing()
}

/// `keep` is the user's answer to a conflict.
#[tauri::command(async)]
pub fn sync_saves(
    state: State<'_, AppState>,
    id: String,
    keep: Option<SaveSide>,
) -> Result<SyncResult> {
    state.sessions.check_closed(&id)?;
    state.sessions.saves().sync(&id, keep)
}

#[tauri::command(async)]
pub fn get_game_size(state: State<'_, AppState>, id: String) -> Result<GameSize> {
    state.library.size(&id)
}

#[tauri::command]
pub fn get_downloads(state: State<'_, AppState>) -> Vec<Download> {
    state.downloads.list()
}

/// Also updates an installed game. Returns once the game is in the queue.
#[tauri::command(async)]
pub fn install_game(state: State<'_, AppState>, id: String) -> Result<()> {
    state.sessions.check_closed(&state.library.base_id(&id))?;
    state.downloads.start(&id, &state.config.games_dir()?)
}

#[tauri::command]
pub fn pause_download(state: State<'_, AppState>, id: String) -> Result<()> {
    state.downloads.pause(&id)
}

#[tauri::command]
pub fn resume_download(state: State<'_, AppState>, id: String) -> Result<()> {
    state.downloads.resume(&id)
}

#[tauri::command(async)]
pub fn cancel_download(state: State<'_, AppState>, id: String) -> Result<()> {
    state.downloads.cancel(&id)
}

#[tauri::command(async)]
pub fn uninstall_game(state: State<'_, AppState>, id: String) -> Result<()> {
    state.sessions.check_closed(&state.library.base_id(&id))?;
    state.downloads.uninstall(&id)
}

/// Returns `None` if the user closed the dialog.
#[tauri::command]
pub async fn pick_games_dir(app: AppHandle) -> Result<Option<PathBuf>> {
    to_path(app.dialog().file().blocking_pick_folder())
}

/// Shows Epic's store inside the window or moves it.
#[tauri::command(async)]
pub fn show_store(app: AppHandle, state: State<'_, AppState>, bounds: Bounds) -> Result<()> {
    store::show(&app, bounds, || state.library.client().web_login_code())
}

#[tauri::command(async)]
pub fn hide_store(app: AppHandle) -> Result<()> {
    store::hide(&app)
}

/// Opens a page in the store or in the user's browser.
#[tauri::command(async)]
pub fn open_store(app: AppHandle, page: StorePage, in_browser: bool) -> Result<()> {
    if in_browser {
        app.opener().open_url(page.url(), None::<&str>)?;
        Ok(())
    } else {
        store::open(&app, &page)
    }
}

#[tauri::command(async)]
pub fn control_store(app: AppHandle, action: StoreAction) -> Result<()> {
    store::act(&app, action)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings> {
    state.config.settings()
}

#[tauri::command]
pub fn save_preferences(
    app: AppHandle,
    state: State<'_, AppState>,
    preferences: Preferences,
) -> Result<()> {
    state.config.save_preferences(&preferences)?;
    if preferences.language != Language::current() {
        preferences.language.make_current();
        store::open(&app, &StorePage::Home)?;
    }
    Ok(())
}

#[tauri::command]
pub fn save_profile(state: State<'_, AppState>, profile: Profile) -> Result<()> {
    state.config.save_profile(&profile)
}

#[tauri::command]
pub fn set_window_glass(window: Window, enabled: bool) -> Result<()> {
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
