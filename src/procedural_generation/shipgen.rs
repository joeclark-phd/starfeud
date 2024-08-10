use capitalize::Capitalize;
use markov_namegen::{CharacterChainGenerator, RandomTextGenerator};

use crate::universe::ship::Ship;


/// Certain markers in the JSON data of a scenario indicate that procedural generation is required.
/// This function reviews the ship data and generates new data when it finds the following tokens:
/// - empty/missing ship name: generate a name
pub fn procedurally_complete_ship_data(ships: &mut Vec<Ship>, ship_name_generator: &mut CharacterChainGenerator) {
    {
        for ship in  ships.iter_mut() {
            if ship.name.is_empty() {
                ship.name = ship_name_generator.generate_one().capitalize();
            }
        }
    }    
}
