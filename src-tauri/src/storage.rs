use crate::models::Game;
use std::{fs, path::PathBuf};

#[derive(Default)]
pub struct GameStore {
    path: Option<PathBuf>,
    games: Vec<Game>,
}

impl GameStore {
    pub fn load(path: PathBuf) -> Result<Self, String> {
        let games = if path.exists() {
            let content = fs::read_to_string(&path).map_err(|error| error.to_string())?;
            serde_json::from_str(&content).map_err(|error| format!("Invalid game library: {error}"))?
        } else {
            Vec::new()
        };
        Ok(Self { path: Some(path), games })
    }

    pub fn list(&self) -> Vec<Game> {
        self.games.clone()
    }

    pub fn add(&mut self, game: Game) -> Result<Game, String> {
        self.games.push(game.clone());
        self.save()?;
        Ok(game)
    }

    fn save(&self) -> Result<(), String> {
        let Some(path) = &self.path else { return Ok(()); };
        let content = serde_json::to_string_pretty(&self.games).map_err(|error| error.to_string())?;
        fs::write(path, content).map_err(|error| error.to_string())?;
        Ok(())
    }
}
