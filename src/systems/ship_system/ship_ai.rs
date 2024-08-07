use crate::{game::{universe::ship::{Ship, ShipMission}, Game}, util::position::Position};
use rand::seq::{IteratorRandom, SliceRandom};

/// Create a ship mission going to any planet.
pub fn go_to_any_planet(game: &Game) -> ShipMission {
    let planets = &game.universe.planets;
    let planet_id = planets.choose(&mut rand::thread_rng()).unwrap().id;
    ShipMission::GoToPlanet { planet_id }
}

/// Create a ship mission going to any planet EXCEPT the one where the ship is currently located.
pub fn go_to_another_planet(game: &Game, ship: &Ship) -> ShipMission {
    match ship.position {
        Position::PlanetPosition { planet_id } => {
            let planets = &game.universe.planets.iter().filter(|p| p.id != planet_id);
            let new_planet_id = planets.clone().choose(&mut rand::thread_rng()).unwrap().id;
            ShipMission::GoToPlanet { planet_id: new_planet_id }
        },
        _ => go_to_any_planet(game)
    }

}