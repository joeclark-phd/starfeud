use std::cell::Ref;

use bufferbuffer::DoubleBuffer;
use log::{debug, trace};
use ship_ai::{go_to_another_planet, go_to_any_planet};

use crate::universe::planet::Planet;
use crate::universe::ship::{Ship, ShipMission};
use crate::util::position::{get_distance_between_positions, get_position_between_positions, Position};

mod ship_ai;

/// Iterate over all ships, and update them according to their current "mission".
pub fn  update_shipbuf(shipbuf: &mut DoubleBuffer<Vec<Ship>>, planets: &Ref<Vec<Planet>>) {

    // Clear the ship buffer and rebuild it completely.  Note: we might optimize in the future by just updating them in place.
    *shipbuf.next() = Vec::new();

    for ship in shipbuf.current().iter() {
        trace!("Ship {} is at position {:?} and doing mission {:?}", ship.name, ship.position, ship.mission);
        let mut new_ship = ship.clone();

        match ship.mission {
            ShipMission::Idle => {
                new_ship.mission = go_to_any_planet(planets);
                debug!("Ship {} was Idle. New mission: {:?}", ship.name, new_ship.mission);
            },
            ShipMission::GoToPlanet{planet_id} => {
                // get distance to planet
                let planet = planets.iter().find(|&x| x.id==planet_id).expect("Destination planet does not exist");
                let distance_from_planet = get_distance_between_positions(&ship.position, &planet.position, planets);
                if distance_from_planet <= ship.speed {
                    // if less than ship speed, arrive at planet
                    new_ship.position = Position::PlanetPosition{planet_id};
                    // now that we've arrived, choose another planet to visit
                    new_ship.mission = go_to_another_planet(&new_ship, planets);
                    debug!("Ship {} has arrived at position {:?}. New mission: {:?}.", ship.name, new_ship.position, new_ship.mission);
                } else {
                    // otherwise, find a position along the path and set position there
                    new_ship.position = get_position_between_positions(&ship.position, &planet.position, &ship.speed, planets);
                }
            }
        }
        // Push the new and updated ship to the "next" buffer for the next step of the simulation.
        shipbuf.next().push(new_ship);
    }
}
