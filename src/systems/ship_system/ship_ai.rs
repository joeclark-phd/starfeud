use rand::seq::{IteratorRandom, SliceRandom};

use crate::{universe::{planet::Planet, ship::{Ship, ShipMission}}, util::position::Position};


/// Create a ship mission going to any planet.
pub fn go_to_any_planet(planets: &Vec<Planet>) -> ShipMission {
    let planet_id = planets.choose(&mut rand::thread_rng()).unwrap().id;
    ShipMission::GoToPlanet { planet_id }
}

/// Create a ship mission going to any planet EXCEPT the one where the ship is currently located.
pub fn go_to_another_planet(ship: &Ship, planets: &Vec<Planet>) -> ShipMission {
    match ship.position {
        Position::PlanetPosition { planet_id } => {
            let other_planets = planets.iter().filter(|p| p.id != planet_id);
            let new_planet_id = other_planets.choose(&mut rand::thread_rng()).unwrap().id;
            ShipMission::GoToPlanet { planet_id: new_planet_id }
        },
        _ => go_to_any_planet(planets)
    }
}