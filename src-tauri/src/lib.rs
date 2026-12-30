mod api;
mod commands;
mod config;
mod error;
mod library;
mod window;

use api::MockEpicClient;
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
        .setup(|app| {
            let config = ConfigStore::open(app.path().app_config_dir()?)?;
            let library = Library::new(
                // Replace with a legendary-backed client when it exists.
                Box::new(MockEpicClient),
                app.path().app_data_dir()?.join("library.json"),
            );
            app.manage(AppState { config, library });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_library,
            commands::set_install_status,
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
