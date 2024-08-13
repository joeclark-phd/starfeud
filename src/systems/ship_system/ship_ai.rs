use rand::seq::{IteratorRandom, SliceRandom};

use crate::{universe::{base::Base, planet::Planet, ship::{Ship, ShipMission}}, util::position::Position};


/// Create a ship mission going to any planet.
pub fn go_to_any_base(bases: &Vec<Base>) -> ShipMission {
    let base_id = bases.choose(&mut rand::thread_rng()).unwrap().id;
    ShipMission::GoToBase { base_id }
}

/// Create a ship mission going to any planet EXCEPT the one where the ship is currently located.
pub fn go_to_another_base(ship: &Ship, bases: &Vec<Base>) -> ShipMission {
    match ship.position {
        Position::BasePosition { base_id } => {
            let other_bases = bases.iter().filter(|b| b.id != base_id);
            let new_base_id = other_bases.choose(&mut rand::thread_rng()).unwrap().id;
            ShipMission::GoToBase { base_id: new_base_id }
        },
        _ => go_to_any_base(bases)
    }
}