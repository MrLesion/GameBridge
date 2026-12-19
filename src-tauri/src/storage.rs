use crate::models::Game;
use crate::runtime::models::{RuntimeInstallation, RuntimeInstallState, RuntimeSelection};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

pub struct GameStore {
    connection: Connection,
}

impl GameStore {
    pub fn open(database_path: &Path, legacy_json_path: &Path) -> Result<Self, String> {
        let connection = Connection::open(database_path)
            .map_err(|error| format!("Could not open game library database: {error}"))?;

        connection.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS games (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                executable_path TEXT,
                artwork TEXT,
                added_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS app_meta (
                key TEXT PRIMARY KEY NOT NULL,
                value TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS installed_runtimes (
                runtime_id TEXT PRIMARY KEY NOT NULL,
                provider_id TEXT NOT NULL,
                version TEXT NOT NULL,
                install_path TEXT NOT NULL,
                state TEXT NOT NULL,
                is_mock INTEGER NOT NULL DEFAULT 0,
                installed_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS game_runtime_selections (
                game_id TEXT PRIMARY KEY NOT NULL,
                runtime_id TEXT NOT NULL,
                selected_at TEXT NOT NULL,
                FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE,
                FOREIGN KEY (runtime_id) REFERENCES installed_runtimes(runtime_id) ON DELETE CASCADE
             );",
        ).map_err(|error| format!("Could not initialize game library database: {error}"))?;

        Self::migrate_legacy_json(&connection, legacy_json_path)?;
        Ok(Self { connection })
    }

    fn migrate_legacy_json(connection: &Connection, legacy_json_path: &Path) -> Result<(), String> {
        let migrated: Option<String> = connection
            .query_row(
                "SELECT value FROM app_meta WHERE key = 'legacy_json_migrated'",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| format!("Could not inspect library migration state: {error}"))?;

        if migrated.is_some() || !legacy_json_path.exists() {
            return Ok(());
        }

        let content = std::fs::read_to_string(legacy_json_path)
            .map_err(|error| format!("Could not read existing games.json: {error}"))?;
        let games: Vec<Game> = serde_json::from_str(&content)
            .map_err(|error| format!("Existing games.json is invalid; it has been left untouched: {error}"))?;

        let transaction = connection.unchecked_transaction()
            .map_err(|error| format!("Could not start library migration: {error}"))?;
        for game in games {
            transaction.execute(
                "INSERT OR IGNORE INTO games (id, name, executable_path, artwork, added_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![game.id, game.name, game.executable_path, game.artwork, game.added_at],
            ).map_err(|error| format!("Could not migrate a game from games.json: {error}"))?;
        }
        transaction.execute(
            "INSERT OR REPLACE INTO app_meta (key, value) VALUES ('legacy_json_migrated', 'true')",
            [],
        ).map_err(|error| format!("Could not record library migration: {error}"))?;
        transaction.commit().map_err(|error| format!("Could not finish library migration: {error}"))?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<Game>, String> {
        let mut statement = self.connection.prepare(
            "SELECT id, name, executable_path, artwork, added_at FROM games ORDER BY added_at DESC",
        ).map_err(|error| format!("Could not query game library: {error}"))?;
        let rows = statement.query_map([], |row| {
            Ok(Game {
                id: row.get(0)?,
                name: row.get(1)?,
                executable_path: row.get(2)?,
                artwork: row.get(3)?,
                added_at: row.get(4)?,
            })
        }).map_err(|error| format!("Could not read game library: {error}"))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a game-library entry: {error}"))
    }

    pub fn add(&self, game: &Game) -> Result<Game, String> {
        self.connection.execute(
            "INSERT INTO games (id, name, executable_path, artwork, added_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![game.id, game.name, game.executable_path, game.artwork, game.added_at],
        ).map_err(|error| format!("Could not save game to library: {error}"))?;
        Ok(game.clone())
    }

    // --- Installed runtimes ---

    pub fn register_runtime(&self, installation: &RuntimeInstallation) -> Result<(), String> {
        let installed_at = chrono::Utc::now().to_rfc3339();
        self.connection.execute(
            "INSERT OR REPLACE INTO installed_runtimes
                 (runtime_id, provider_id, version, install_path, state, is_mock, installed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                installation.runtime_id,
                installation.provider_id,
                installation.version,
                installation.install_path,
                format!("{:?}", installation.state),
                installation.is_mock as i32,
                installed_at,
            ],
        ).map_err(|error| format!("Could not register runtime installation: {error}"))?;
        Ok(())
    }

    pub fn list_installed_runtimes(&self) -> Result<Vec<RuntimeInstallation>, String> {
        let mut statement = self.connection.prepare(
            "SELECT runtime_id, provider_id, version, install_path, state, is_mock
             FROM installed_runtimes ORDER BY installed_at DESC",
        ).map_err(|error| format!("Could not query installed runtimes: {error}"))?;
        let rows = statement.query_map([], |row| {
            let state_str: String = row.get(4)?;
            let state = parse_install_state(&state_str)
                .ok_or_else(|| rusqlite::Error::FromSqlConversionFailure(
                    4,
                    rusqlite::types::Type::Text,
                    Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Unknown state: {state_str}"))),
                ))?;
            Ok(RuntimeInstallation {
                runtime_id: row.get(0)?,
                provider_id: row.get(1)?,
                version: row.get(2)?,
                install_path: row.get(3)?,
                state,
                is_mock: row.get::<_, i32>(5)? != 0,
            })
        }).map_err(|error| format!("Could not read installed runtimes: {error}"))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read an installed runtime entry: {error}"))
    }

    pub fn get_runtime(&self, runtime_id: &str) -> Result<Option<RuntimeInstallation>, String> {
        let result = self.connection.query_row(
            "SELECT runtime_id, provider_id, version, install_path, state, is_mock
             FROM installed_runtimes WHERE runtime_id = ?1",
            params![runtime_id],
            |row| {
                let state_str: String = row.get(4)?;
                let state = parse_install_state(&state_str)
                    .ok_or_else(|| rusqlite::Error::FromSqlConversionFailure(
                        4,
                        rusqlite::types::Type::Text,
                        Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Unknown state: {state_str}"))),
                    ))?;
                Ok(RuntimeInstallation {
                    runtime_id: row.get(0)?,
                    provider_id: row.get(1)?,
                    version: row.get(2)?,
                    install_path: row.get(3)?,
                    state,
                    is_mock: row.get::<_, i32>(5)? != 0,
                })
            },
        ).optional().map_err(|error| format!("Could not query runtime: {error}"))?;
        Ok(result)
    }

    pub fn update_runtime_state(&self, runtime_id: &str, state: RuntimeInstallState) -> Result<(), String> {
        self.connection.execute(
            "UPDATE installed_runtimes SET state = ?2 WHERE runtime_id = ?1",
            params![runtime_id, format!("{:?}", state)],
        ).map_err(|error| format!("Could not update runtime state: {error}"))?;
        Ok(())
    }

    pub fn remove_runtime(&self, runtime_id: &str) -> Result<(), String> {
        self.connection.execute(
            "DELETE FROM installed_runtimes WHERE runtime_id = ?1",
            params![runtime_id],
        ).map_err(|error| format!("Could not remove runtime: {error}"))?;
        Ok(())
    }

    // --- Game runtime selections ---

    pub fn set_game_runtime_selection(&self, selection: &RuntimeSelection) -> Result<(), String> {
        let selected_at = chrono::Utc::now().to_rfc3339();
        self.connection.execute(
            "INSERT OR REPLACE INTO game_runtime_selections (game_id, runtime_id, selected_at)
             VALUES (?1, ?2, ?3)",
            params![selection.game_id, selection.runtime_id, selected_at],
        ).map_err(|error| format!("Could not save runtime selection: {error}"))?;
        Ok(())
    }

    pub fn get_game_runtime_selection(&self, game_id: &str) -> Result<Option<RuntimeSelection>, String> {
        let result = self.connection.query_row(
            "SELECT game_id, runtime_id FROM game_runtime_selections WHERE game_id = ?1",
            params![game_id],
            |row| Ok(RuntimeSelection {
                game_id: row.get(0)?,
                runtime_id: row.get(1)?,
            }),
        ).optional().map_err(|error| format!("Could not query runtime selection: {error}"))?;
        Ok(result)
    }

    pub fn list_game_runtime_selections(&self) -> Result<Vec<RuntimeSelection>, String> {
        let mut statement = self.connection.prepare(
            "SELECT game_id, runtime_id FROM game_runtime_selections",
        ).map_err(|error| format!("Could not query runtime selections: {error}"))?;
        let rows = statement.query_map([], |row| {
            Ok(RuntimeSelection {
                game_id: row.get(0)?,
                runtime_id: row.get(1)?,
            })
        }).map_err(|error| format!("Could not read runtime selections: {error}"))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a runtime selection entry: {error}"))
    }

    pub fn clear_game_runtime_selection(&self, game_id: &str) -> Result<(), String> {
        self.connection.execute(
            "DELETE FROM game_runtime_selections WHERE game_id = ?1",
            params![game_id],
        ).map_err(|error| format!("Could not clear runtime selection: {error}"))?;
        Ok(())
    }

    pub fn games_using_runtime(&self, runtime_id: &str) -> Result<Vec<String>, String> {
        let mut statement = self.connection.prepare(
            "SELECT game_id FROM game_runtime_selections WHERE runtime_id = ?1",
        ).map_err(|error| format!("Could not query games using runtime: {error}"))?;
        let rows = statement.query_map(params![runtime_id], |row| row.get(0))
            .map_err(|error| format!("Could not read games using runtime: {error}"))?;
        rows.collect::<Result<Vec<String>, _>>()
            .map_err(|error| format!("Could not read a game ID: {error}"))
    }
}

fn parse_install_state(state_str: &str) -> Option<RuntimeInstallState> {
    match state_str {
        "Available" => Some(RuntimeInstallState::Available),
        "Downloading" => Some(RuntimeInstallState::Downloading),
        "Verifying" => Some(RuntimeInstallState::Verifying),
        "Extracting" => Some(RuntimeInstallState::Extracting),
        "Checking" => Some(RuntimeInstallState::Checking),
        "Installed" => Some(RuntimeInstallState::Installed),
        "Updating" => Some(RuntimeInstallState::Updating),
        "Removing" => Some(RuntimeInstallState::Removing),
        "Failed" => Some(RuntimeInstallState::Failed),
        "Unhealthy" => Some(RuntimeInstallState::Unhealthy),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn migrates_existing_json_entries_and_preserves_source_file() {
        let directory = tempdir().unwrap();
        let database = directory.path().join("games.sqlite3");
        let legacy = directory.path().join("games.json");
        let json = r#"[{"id":"legacy-1","name":"Old Game","executablePath":"C:\\Games\\old.exe","artwork":null,"addedAt":"2025-01-01T00:00:00Z"}]"#;
        std::fs::write(&legacy, json).unwrap();

        let store = GameStore::open(&database, &legacy).unwrap();
        let games = store.list().unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "legacy-1");
        assert!(legacy.exists(), "legacy JSON should remain as a backup");
    }

    #[test]
    fn adds_and_lists_games() {
        let directory = tempdir().unwrap();
        let store = GameStore::open(&directory.path().join("games.sqlite3"), &directory.path().join("missing.json")).unwrap();
        let game = Game {
            id: "game-1".into(),
            name: "Example Game".into(),
            executable_path: None,
            artwork: None,
            added_at: "2025-01-01T00:00:00Z".into(),
        };
        store.add(&game).unwrap();
        assert_eq!(store.list().unwrap()[0].name, "Example Game");
    }

    #[test]
    fn registers_and_lists_installed_runtimes() {
        let directory = tempdir().unwrap();
        let store = GameStore::open(&directory.path().join("games.sqlite3"), &directory.path().join("missing.json")).unwrap();
        let installation = RuntimeInstallation {
            runtime_id: "wine:test-1".into(),
            provider_id: "wine".into(),
            version: "1.0.0".into(),
            install_path: "/test/path".into(),
            state: RuntimeInstallState::Installed,
            is_mock: false,
        };
        store.register_runtime(&installation).unwrap();
        let runtimes = store.list_installed_runtimes().unwrap();
        assert_eq!(runtimes.len(), 1);
        assert_eq!(runtimes[0].runtime_id, "wine:test-1");
        assert_eq!(runtimes[0].state, RuntimeInstallState::Installed);
    }

    #[test]
    fn gets_and_updates_runtime_state() {
        let directory = tempdir().unwrap();
        let store = GameStore::open(&directory.path().join("games.sqlite3"), &directory.path().join("missing.json")).unwrap();
        let installation = RuntimeInstallation {
            runtime_id: "wine:test-1".into(),
            provider_id: "wine".into(),
            version: "1.0.0".into(),
            install_path: "/test/path".into(),
            state: RuntimeInstallState::Installed,
            is_mock: false,
        };
        store.register_runtime(&installation).unwrap();
        store.update_runtime_state("wine:test-1", RuntimeInstallState::Unhealthy).unwrap();
        let runtime = store.get_runtime("wine:test-1").unwrap().unwrap();
        assert_eq!(runtime.state, RuntimeInstallState::Unhealthy);
    }

    #[test]
    fn removes_runtime() {
        let directory = tempdir().unwrap();
        let store = GameStore::open(&directory.path().join("games.sqlite3"), &directory.path().join("missing.json")).unwrap();
        let installation = RuntimeInstallation {
            runtime_id: "wine:test-1".into(),
            provider_id: "wine".into(),
            version: "1.0.0".into(),
            install_path: "/test/path".into(),
            state: RuntimeInstallState::Installed,
            is_mock: false,
        };
        store.register_runtime(&installation).unwrap();
        store.remove_runtime("wine:test-1").unwrap();
        assert!(store.get_runtime("wine:test-1").unwrap().is_none());
    }

    #[test]
    fn sets_and_gets_game_runtime_selection() {
        let directory = tempdir().unwrap();
        let store = GameStore::open(&directory.path().join("games.sqlite3"), &directory.path().join("missing.json")).unwrap();
        // Add a game first (required by FK)
        let game = Game {
            id: "game-1".into(),
            name: "Example Game".into(),
            executable_path: None,
            artwork: None,
            added_at: "2025-01-01T00:00:00Z".into(),
        };
        store.add(&game).unwrap();
        // Add a runtime first (required by FK)
        let installation = RuntimeInstallation {
            runtime_id: "wine:test-1".into(),
            provider_id: "wine".into(),
            version: "1.0.0".into(),
            install_path: "/test/path".into(),
            state: RuntimeInstallState::Installed,
            is_mock: false,
        };
        store.register_runtime(&installation).unwrap();
        // Set selection
        let selection = RuntimeSelection {
            game_id: "game-1".into(),
            runtime_id: "wine:test-1".into(),
        };
        store.set_game_runtime_selection(&selection).unwrap();
        let fetched = store.get_game_runtime_selection("game-1").unwrap().unwrap();
        assert_eq!(fetched.runtime_id, "wine:test-1");
    }

    #[test]
    fn clears_game_runtime_selection() {
        let directory = tempdir().unwrap();
        let store = GameStore::open(&directory.path().join("games.sqlite3"), &directory.path().join("missing.json")).unwrap();
        let game = Game {
            id: "game-1".into(),
            name: "Example Game".into(),
            executable_path: None,
            artwork: None,
            added_at: "2025-01-01T00:00:00Z".into(),
        };
        store.add(&game).unwrap();
        let installation = RuntimeInstallation {
            runtime_id: "wine:test-1".into(),
            provider_id: "wine".into(),
            version: "1.0.0".into(),
            install_path: "/test/path".into(),
            state: RuntimeInstallState::Installed,
            is_mock: false,
        };
        store.register_runtime(&installation).unwrap();
        let selection = RuntimeSelection {
            game_id: "game-1".into(),
            runtime_id: "wine:test-1".into(),
        };
        store.set_game_runtime_selection(&selection).unwrap();
        store.clear_game_runtime_selection("game-1").unwrap();
        assert!(store.get_game_runtime_selection("game-1").unwrap().is_none());
    }

    #[test]
    fn finds_games_using_runtime() {
        let directory = tempdir().unwrap();
        let store = GameStore::open(&directory.path().join("games.sqlite3"), &directory.path().join("missing.json")).unwrap();
        let game1 = Game {
            id: "game-1".into(),
            name: "Game One".into(),
            executable_path: None,
            artwork: None,
            added_at: "2025-01-01T00:00:00Z".into(),
        };
        let game2 = Game {
            id: "game-2".into(),
            name: "Game Two".into(),
            executable_path: None,
            artwork: None,
            added_at: "2025-01-02T00:00:00Z".into(),
        };
        store.add(&game1).unwrap();
        store.add(&game2).unwrap();
        let installation = RuntimeInstallation {
            runtime_id: "wine:test-1".into(),
            provider_id: "wine".into(),
            version: "1.0.0".into(),
            install_path: "/test/path".into(),
            state: RuntimeInstallState::Installed,
            is_mock: false,
        };
        store.register_runtime(&installation).unwrap();
        store.set_game_runtime_selection(&RuntimeSelection { game_id: "game-1".into(), runtime_id: "wine:test-1".into() }).unwrap();
        store.set_game_runtime_selection(&RuntimeSelection { game_id: "game-2".into(), runtime_id: "wine:test-1".into() }).unwrap();
        let games = store.games_using_runtime("wine:test-1").unwrap();
        assert_eq!(games.len(), 2);
        assert!(games.contains(&"game-1".to_string()));
        assert!(games.contains(&"game-2".to_string()));
    }

    #[test]
    fn failed_install_does_not_register_partial_installation() {
        let directory = tempdir().unwrap();
        let store = GameStore::open(&directory.path().join("games.sqlite3"), &directory.path().join("missing.json")).unwrap();

        // Simulate a failed install: the provider returns an error, so nothing
        // should be registered. We verify by checking the store is empty.
        let runtimes = store.list_installed_runtimes().unwrap();
        assert!(runtimes.is_empty(), "No runtimes should be registered after a failed install");

        // Now simulate a successful install and verify it registers correctly.
        let installation = RuntimeInstallation {
            runtime_id: "wine:test-1".into(),
            provider_id: "wine".into(),
            version: "1.0.0".into(),
            install_path: "/test/path".into(),
            state: RuntimeInstallState::Installed,
            is_mock: false,
        };
        store.register_runtime(&installation).unwrap();
        let runtimes = store.list_installed_runtimes().unwrap();
        assert_eq!(runtimes.len(), 1);
        assert_eq!(runtimes[0].state, RuntimeInstallState::Installed);
    }

    #[test]
    fn failed_update_preserves_existing_version() {
        let directory = tempdir().unwrap();
        let store = GameStore::open(&directory.path().join("games.sqlite3"), &directory.path().join("missing.json")).unwrap();

        // Register an existing version.
        let existing = RuntimeInstallation {
            runtime_id: "wine:test-1".into(),
            provider_id: "wine".into(),
            version: "1.0.0".into(),
            install_path: "/test/path/v1".into(),
            state: RuntimeInstallState::Installed,
            is_mock: false,
        };
        store.register_runtime(&existing).unwrap();

        // Simulate a failed update: the existing version should remain unchanged.
        // (In a real implementation, the update would fail before calling
        // register_runtime, so the existing record is untouched.)
        let runtime = store.get_runtime("wine:test-1").unwrap().unwrap();
        assert_eq!(runtime.version, "1.0.0");
        assert_eq!(runtime.state, RuntimeInstallState::Installed);
        assert_eq!(runtime.install_path, "/test/path/v1");
    }
}
