mod api;
mod commands;
mod config;
mod error;
mod library;
mod login_window;
mod window;

use api::LegendaryClient;
use config::ConfigStore;
use library::Library;
use tauri::Manager;

/// State shared by all Tauri commands.
pub struct AppState {
    config: ConfigStore,
    library: Library,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let config = ConfigStore::open(app.path().app_config_dir()?)?;
            let data_dir = app.path().app_data_dir()?;
            let library = Library::new(
                Box::new(LegendaryClient::new(data_dir.join("legendary"))?),
                data_dir.join("library-cache.json"),
            );
            app.manage(AppState { config, library });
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
        .run(tauri::generate_context!())
        .expect("failed to start the application");
}
