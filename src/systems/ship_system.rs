use log::{debug, trace};
use ship_ai::{go_to_another_planet, go_to_any_planet};

use crate::{game::{universe::ship::ShipMission, Game}, util::position::Position};

mod ship_ai;

/// Iterate over all ships, and update them according to their current "mission".
pub fn update_ships(game: &Game) {
    let mut ships = game.universe.ships.borrow_mut();

    for ship in ships.iter_mut() {
        trace!("Ship {} is at position {:?} and doing mission {:?}", ship.name, ship.position, ship.mission);
        match ship.mission {
            ShipMission::Idle => {
                ship.mission = go_to_any_planet(game);
                debug!("Ship {} was Idle. New mission: {:?}", ship.name, ship.mission);
            },
            ShipMission::GoToPlanet{planet_id} => {
                // get distance to planet
                let planet = game.universe.planets.iter().find(|&x| x.id==planet_id).expect("Destination planet does not exist");
                let distance_from_planet = game.universe.get_distance_between_positions(&ship.position, &planet.position);
                if(distance_from_planet <= ship.speed) {
                    // if less than ship speed, arrive at planet
                    ship.position = Position::PlanetPosition{planet_id};
                    // now that we've arrived, choose another planet to visit
                    ship.mission = go_to_another_planet(game, ship);
                    debug!("Ship {} has arrived at position {:?}. New mission: {:?}.", ship.name, ship.position, ship.mission);
                } else {
                    // otherwise, find a position along the path and set position there
                    ship.position = game.universe.get_position_between_positions(&ship.position, &planet.position, &ship.speed);
                }
            }
        }
    }


}