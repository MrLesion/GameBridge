use crate::{models::{AddGameRequest, Game, SystemInfo}, platform, storage::GameStore};
use std::{fs::File, path::Path, sync::Mutex};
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
    store.list()
}

#[tauri::command]
pub fn add_game(request: AddGameRequest, store: State<'_, Mutex<GameStore>>) -> Result<Game, String> {
    let executable_path = request.executable_path
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    let suggested_name = match executable_path.as_deref() {
        Some(path) => {
            validate_executable(path)?;
            executable_name(path)?
        }
        None => String::new(),
    };

    let name = request.name.unwrap_or_default().trim().to_string();
    let name = if name.is_empty() { suggested_name } else { name };
    if name.is_empty() {
        return Err("Enter a game name or select a Windows .exe file.".into());
    }

    let game = Game {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        executable_path,
        artwork: None,
        added_at: chrono::Utc::now().to_rfc3339(),
    };

    store.lock().map_err(|_| "Game store lock poisoned".to_string())?.add(&game)
}

fn validate_executable(path: &str) -> Result<(), String> {
    let file_path = Path::new(path);
    let metadata = std::fs::metadata(file_path)
        .map_err(|_| format!("The selected executable could not be found or accessed: {path}"))?;
    if !metadata.is_file() {
        return Err("The selected path is not a file. Choose a Windows .exe file.".into());
    }
    let extension = file_path.extension().and_then(|value| value.to_str()).unwrap_or_default();
    if !extension.eq_ignore_ascii_case("exe") {
        return Err("The selected file must have a .exe extension.".into());
    }
    File::open(file_path)
        .map_err(|_| format!("The selected executable cannot be read due to filesystem permissions: {path}"))?;
    Ok(())
}

fn executable_name(path: &str) -> Result<String, String> {
    // Handle Windows paths consistently even when the code is unit-tested on macOS.
    let file_name = path.rsplit(|character| character == '/' || character == '\\')
        .next()
        .unwrap_or_default();
    let file_stem = if file_name.to_ascii_lowercase().ends_with(".exe") {
        &file_name[..file_name.len() - 4]
    } else {
        file_name
    }.trim();
    if file_stem.is_empty() {
        return Err("Could not derive a game name from the selected executable.".into());
    }
    Ok(file_stem.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn accepts_exe_extension_case_insensitively() {
        let directory = tempdir().unwrap();
        let executable = directory.path().join("Game.EXE");
        fs::write(&executable, b"test").unwrap();
        assert!(validate_executable(executable.to_str().unwrap()).is_ok());
    }

    #[test]
    fn rejects_missing_file() {
        let directory = tempdir().unwrap();
        let executable = directory.path().join("missing.exe");
        assert!(validate_executable(executable.to_str().unwrap()).unwrap_err().contains("could not be found"));
    }

    #[test]
    fn rejects_directory() {
        let directory = tempdir().unwrap();
        assert!(validate_executable(directory.path().to_str().unwrap()).unwrap_err().contains("not a file"));
    }

    #[test]
    fn rejects_non_exe_file() {
        let directory = tempdir().unwrap();
        let file = directory.path().join("readme.txt");
        fs::write(&file, b"test").unwrap();
        assert!(validate_executable(file.to_str().unwrap()).unwrap_err().contains(".exe extension"));
    }

    #[test]
    fn derives_name_from_executable_filename() {
        assert_eq!(executable_name(r"C:\Games\Example Game\Game.exe").unwrap(), "Game");
        assert_eq!(executable_name("/Applications/game.exe").unwrap(), "game");
    }
}
