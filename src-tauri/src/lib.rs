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
        .manage(Mutex::new(GameStore::default()))
        .setup(|app| {
            let app_data = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data)?;
            let store = GameStore::load(app_data.join("games.json"))?;
            *app.state::<Mutex<GameStore>>()
                .lock()
                .map_err(|_| std::io::Error::other("Game store lock poisoned"))? = store;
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
