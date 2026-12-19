mod commands;
mod models;
mod platform;
mod runtime;
mod storage;

use std::sync::Mutex;
use tauri::Manager;
use storage::GameStore;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data)?;
            let store = GameStore::open(&app_data.join("games.sqlite3"), &app_data.join("games.json"))
                .map_err(std::io::Error::other)?;
            app.manage(Mutex::new(store));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_system_info,
            commands::list_games,
            commands::add_game
        ])
        .run(tauri::generate_context!())
        .expect("error while running GameBridge");
}
