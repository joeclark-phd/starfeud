use std::fs::File;

use log::info;
use planet::Planet;
use serde::Deserialize;

mod planet;

#[derive(Debug, Deserialize)]
pub struct Game {
    pub done: bool,
    pub turn: usize,
    pub planets: Vec<Planet>,
}

impl Game {
    pub fn initialize() -> Self {
        // TODO: take file name from some kind of menu
        let file = File::open("resources/scenarios/sim.json").expect("file should open read only");
        let game: Game = serde_json::from_reader(file).expect("JSON was not well-formatted");
        // TODO: set "turn" and "done" here rather than getting them from the file
        for p in &game.planets {
            info!("Found planet {}",p.name);
        }
        game
    }
}