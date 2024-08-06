use std::fs::File;

use log::info;
use serde::Deserialize;
use universe::Universe;

pub mod universe;

#[derive(Debug, Deserialize)]
pub struct Game {
    pub done: bool,
    pub turn: usize,
    pub universe: Universe,
}

impl Game {
    pub fn initialize() -> Self {
        // TODO: take file name from some kind of menu
        let file = File::open("resources/scenarios/sim.json").expect("file should open read only");
        let universe: Universe = serde_json::from_reader(file).expect("JSON was not well-formatted");
        // TODO: interpret certain markers in the JSON as signals to do procedural generation, and do it.  For example, names.

        // Describe the data in the scenario
        info!("Universe initialized: {:?}",universe);


        Self {
            done: false,
            turn: 0,
            universe
        }
    }
}