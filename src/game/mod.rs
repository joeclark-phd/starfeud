use log::info;
use planet::Planet;

mod planet;

pub struct Game {
    pub done: bool,
    pub turn: usize,
    pub planets: Vec<Planet>,
}

impl Game {
    pub fn initialize() -> Self {
        // TODO: read planets and things from file on disk
        let game = Self {
            done: false,
            turn: 0,
            planets: vec![Planet{name: "Mars".to_string()}],
        };
        for p in &game.planets {
            info!("Found planet {}",p.name);
        }
        game
    }
}