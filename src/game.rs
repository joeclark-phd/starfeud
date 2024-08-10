
use markov_namegen::CharacterChainGenerator;

use crate::procedural_generation::shipgen::create_ship_name_generator;

#[derive(Debug)]
pub struct Game {
    pub done: bool,
    pub turn: usize,
    pub ship_name_generator: CharacterChainGenerator,
}

impl Game {
    pub fn initialize() -> Self {
        Self {
            done: false,
            turn: 0,
            ship_name_generator: create_ship_name_generator()
        }
    }






}