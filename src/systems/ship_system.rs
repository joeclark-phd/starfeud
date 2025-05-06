use std::cell::Ref;
use std::collections::HashMap;

use bufferbuffer::DoubleBuffer;
use log::{debug, trace};
use ship_ai::{go_to_another_base, go_to_any_base, plan_a_trading_mission};

use crate::universe::base::Base;
use crate::universe::planet::Planet;
use crate::universe::ship::{Ship, ShipMission};
use crate::util::position::{get_distance_between_positions, get_position_between_positions, Position};

mod ship_ai;

/// Iterate over all ships, and update them according to their current "mission".
pub fn  update_shipbuf(shipbuf: &mut DoubleBuffer<HashMap<usize,Ship>>, planets: &HashMap<usize,Planet>, bases: &HashMap<usize,Base>) {

    // Clear the ship buffer and rebuild it completely.  Note: we might optimize in the future by just updating them in place.
    *shipbuf.next() = HashMap::new();

    for (ship_id,ship) in shipbuf.current().iter() {
        trace!("Ship {} is at position {:?} and doing missions {:?}", ship.name, ship.position, ship.mission_queue);
        let mut new_ship = ship.clone();


        match new_ship.mission_queue.front() {
            None => {
                // If ship is Idle, consider the options and select a job or trade.  
                // Queue up orders: refuel if needed, travel to cargo pickup base, buy and load cargo, travel to dropoff base, unload and sell cargo.
                new_ship.mission_queue = plan_a_trading_mission(ship, bases, planets);
            }
            Some(mission) => {
                // If ship has missions queued up: carry them out. If finished, set Idle.
                match mission {

                    ShipMission::GoToBase{base_id} => {
                        // get distance to base
                        let base = bases.get(base_id).expect("Destination base does not exist."); // TODO: do something if base in fact despawns, is destroyed, etc
                        let distance_from_base = get_distance_between_positions(&ship.position, &base.position, planets, bases);
                        if distance_from_base <= ship.speed {
                            // if less than ship speed, arrive at base
                            new_ship.position = Position::BasePosition { base_id: *base_id };
                            debug!("Ship {} has arrived at position {:?}.", new_ship.name, new_ship.position);
                            new_ship.mission_queue.pop_front();
                        } else {
                            // otherwise, find a position along the path and set position there
                            new_ship.position = get_position_between_positions(&ship.position, &base.position, &ship.speed, planets, bases);
                        }
                    }

                    ShipMission::BuyAndLoadCommodity(commodity) => {
                        // TODO: issue an "order" to an event queue to check availability and price, decrement ship money and increment base money, decrement base inventory, increment ship cargo, and pop this order
                        // TODO: take time to load cargo, tracking progress
                        // TODO: cargo actually owned by "company"; the BUY order and LOAD order should be separated
                        debug!("Ship {} is buying and loading commodity {}", new_ship.name, commodity);
                        new_ship.mission_queue.pop_front();
                    }

                    ShipMission::UnloadAndSellCommodity(commodity) => {
                        // TODO: before unloading, maybe check if it's still a good trade
                        // TODO: unload cargo over time, tracking progress
                        // TODO: issue an "order" to sell cargo
                        debug!("Ship {} is unloading and selling commodity {}", new_ship.name, commodity);
                        new_ship.mission_queue.pop_front();
                    }

                }
            }
        }

        // Push the new and updated ship to the "next" buffer for the next step of the simulation.
        shipbuf.next().insert(*ship_id, new_ship);
    }
}
