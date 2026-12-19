use crate::{models::{AddGameRequest, Game, SystemInfo}, platform, storage::GameStore};
use std::sync::Mutex;
use tauri::State;

#[tauri::command]
pub fn get_system_info() -> SystemInfo {
    SystemInfo {
        os: platform::os_name().to_string(),
        architecture: std::env::consts::ARCH.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[tauri::command]
pub fn list_games(store: State<'_, Mutex<GameStore>>) -> Result<Vec<Game>, String> {
    let store = store.lock().map_err(|_| "Game store lock poisoned".to_string())?;
    Ok(store.list())
}

#[tauri::command]
pub fn add_game(request: AddGameRequest, store: State<'_, Mutex<GameStore>>) -> Result<Game, String> {
    let name = request.name.trim();
    if name.is_empty() {
        return Err("Game name cannot be empty".into());
    }
    let game = Game {
        id: uuid::Uuid::new_v4().to_string(),
        name: name.to_string(),
        executable_path: request.executable_path.filter(|value| !value.trim().is_empty()),
        artwork: None,
        added_at: chrono::Utc::now().to_rfc3339(),
    };
    store.lock().map_err(|_| "Game store lock poisoned".to_string())?.add(game)
}
