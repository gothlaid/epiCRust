mod api;
mod commands;
mod config;
mod downloads;
mod error;
mod language;
mod library;
mod login_window;
mod saves;
mod sessions;
mod store;
mod window;

use std::sync::Arc;

use api::LegendaryClient;
use config::ConfigStore;
use downloads::{Downloads, Event};
use library::Library;
use saves::Saves;
use sessions::Sessions;
use tauri::{Emitter, Manager, RunEvent, WindowEvent};

/// State shared by all Tauri commands.
pub struct AppState {
    config: ConfigStore,
    library: Arc<Library>,
    downloads: Downloads,
    sessions: Sessions,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let config = ConfigStore::open(app.path().app_config_dir()?)?;
            // Damaged settings are reported once the window is open.
            if let Ok(preferences) = config.preferences() {
                preferences.language.make_current();
            }
            let data_dir = app.path().app_data_dir()?;
            let library = Arc::new(Library::new(
                Arc::new(LegendaryClient::new(data_dir.join("legendary"))?),
                data_dir.join("library-cache.json"),
            ));
            let handle = app.handle().clone();
            let downloads = Downloads::open(
                library.clone(),
                data_dir.join("downloads.json"),
                // Sending fails only while the window is closing.
                move |event| {
                    let _ = match event {
                        Event::Changed(list) => handle.emit("downloads", list),
                        Event::LibraryChanged => handle.emit("library", ()),
                    };
                },
            );
            downloads.run_next();
            let handle = app.handle().clone();
            let sessions = Sessions::new(
                library.clone(),
                Saves::new(library.clone(), data_dir.join("saves")),
                move |event| {
                    let _ = match event {
                        sessions::Event::Playing(ids) => handle.emit("playing", ids),
                        sessions::Event::Synced(result) => handle.emit("saves", result),
                    };
                },
            );
            app.manage(AppState {
                config,
                library,
                downloads,
                sessions,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_library,
            commands::refresh_library,
            commands::get_account,
            commands::request_login_code,
            commands::open_login_page,
            commands::login,
            commands::logout,
            commands::launch_game,
            commands::open_in_partner,
            commands::open_partner_page,
            commands::activate_ubisoft,
            commands::get_playing,
            commands::sync_saves,
            commands::get_game_size,
            commands::get_downloads,
            commands::install_game,
            commands::pause_download,
            commands::resume_download,
            commands::cancel_download,
            commands::uninstall_game,
            commands::pick_games_dir,
            commands::show_store,
            commands::hide_store,
            commands::open_store,
            commands::control_store,
            commands::get_settings,
            commands::save_preferences,
            commands::save_profile,
            commands::set_window_glass,
            commands::save_theme,
            commands::export_theme,
            commands::import_theme,
            commands::pick_background,
            commands::save_custom_css,
        ])
        .build(tauri::generate_context!())
        .expect("failed to start the application")
        .run(|app, event| match event {
            // Pop-ups of the store would otherwise keep the app running.
            RunEvent::WindowEvent {
                label,
                event: WindowEvent::Destroyed,
                ..
            } if label == "main" => {
                for window in app.windows().values() {
                    let _ = window.destroy();
                }
            }
            RunEvent::Exit => app.state::<AppState>().downloads.shut_down(),
            _ => {}
        });
}
