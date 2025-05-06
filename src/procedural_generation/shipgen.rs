use std::{collections::HashMap, fs::File, io::{BufRead, BufReader}};

use capitalize::Capitalize;
use markov_namegen::{CharacterChainGenerator, RandomTextGenerator};

use crate::universe::ship::Ship;

/// Create a tool for generating new ship names.
pub fn create_ship_name_generator() -> CharacterChainGenerator {
    let file_path = format!("resources/ship_names.txt");
    let file = File::open(file_path).unwrap();
    let reader = BufReader::new(file);
    let lines = reader.lines().map(|l| l.unwrap());
    CharacterChainGenerator::builder()
        .with_pattern("^[A-Za-z]{4,8}$")
        .train(lines)
        .build()
}

/// Certain markers in the JSON data of a scenario indicate that procedural generation is required.
/// This function reviews the ship data and generates new data when it finds the following tokens:
/// - empty/missing ship name: generate a name
pub fn procedurally_complete_ship_data(ships: &mut HashMap<usize, Ship>, ship_name_generator: &mut CharacterChainGenerator) {
    {
        for (_,ship) in  ships.iter_mut() {
            if ship.name.is_empty() {
                ship.name = ship_name_generator.generate_one().capitalize();
            }
        }
    }    
}
