use std::cell::Ref;
use std::collections::HashMap;

use bufferbuffer::DoubleBuffer;
use log::{debug, trace};
use ship_ai::{go_to_another_base, go_to_any_base};

use crate::universe::base::Base;
use crate::universe::planet::Planet;
use crate::universe::ship::{Ship, ShipMission};
use crate::util::position::{get_distance_between_positions, get_position_between_positions, Position};

mod ship_ai;

/// Iterate over all ships, and update them according to their current "mission".
pub fn  update_shipbuf(shipbuf: &mut DoubleBuffer<HashMap<u64,Ship>>, planets: &Ref<HashMap<u64,Planet>>, bases: &Ref<HashMap<u64,Base>>) {

    // Clear the ship buffer and rebuild it completely.  Note: we might optimize in the future by just updating them in place.
    *shipbuf.next() = HashMap::new();

    for (ship_id,ship) in shipbuf.current().iter() {
        trace!("Ship {} is at position {:?} and doing mission {:?}", ship.name, ship.position, ship.mission);
        let mut new_ship = ship.clone();

        match ship.mission {
            ShipMission::Idle => {
                new_ship.mission = go_to_any_base(bases);
                debug!("Ship {} was Idle. New mission: {:?}", ship.name, new_ship.mission);
            },
            ShipMission::GoToBase{base_id} => {
                // get distance to planet
                let base = bases.get(&base_id).expect("Destination base does not exist.");
                let distance_from_planet = get_distance_between_positions(&ship.position, &base.position, planets, bases);
                if distance_from_planet <= ship.speed {
                    // if less than ship speed, arrive at planet
                    new_ship.position = Position::BasePosition { base_id };
                    // now that we've arrived, choose another planet to visit
                    new_ship.mission = go_to_another_base(&new_ship, bases);
                    debug!("Ship {} has arrived at position {:?}. New mission: {:?}.", ship.name, new_ship.position, new_ship.mission);
                } else {
                    // otherwise, find a position along the path and set position there
                    new_ship.position = get_position_between_positions(&ship.position, &base.position, &ship.speed, planets, bases);
                }
            }
        }
        // Push the new and updated ship to the "next" buffer for the next step of the simulation.
        shipbuf.next().insert(*ship_id, new_ship);
    }
}
