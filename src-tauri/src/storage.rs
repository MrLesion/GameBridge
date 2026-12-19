use crate::models::Game;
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
}
