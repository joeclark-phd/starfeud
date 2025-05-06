use std::collections::{HashMap, VecDeque};

use log::debug;
use rand::{seq::{IteratorRandom, SliceRandom}, Rng};

use crate::{universe::{base::Base, planet::Planet, ship::{Ship, ShipMission}}, util::position::Position};


/// Create a ship mission going to any planet.
pub fn go_to_any_base(bases: &HashMap<usize, Base>) -> ShipMission {
    let (base_id,_) = bases.iter().choose(&mut rand::thread_rng()).unwrap();
    ShipMission::GoToBase { base_id: *base_id }
}

/// Create a ship mission going to any planet EXCEPT the one where the ship is currently located.
pub fn go_to_another_base(ship: &Ship, bases: &HashMap<usize, Base>) -> ShipMission {
    match ship.position {
        Position::BasePosition { base_id } => {
            let other_bases = bases.iter().filter(|(id,_)| **id != base_id);
            let (new_base_id,_) = other_bases.choose(&mut rand::thread_rng()).unwrap();
            ShipMission::GoToBase { base_id: *new_base_id }
        },
        _ => go_to_any_base(bases)
    }
}

// TODO: A function that looks at all the commodity markets (at bases) and finds the best opportunity for arbitrage.
//       Consider potential profit PER TIME so that ships will prefer short voyages to long ones.
//       (Eventually, add fuel cost projections into the calculation).
//       Then, create the mission queue to carry out the trade.
pub fn plan_a_trading_mission(ship: &Ship, bases: &HashMap<usize, Base>, planets: &HashMap<usize, Planet>) -> VecDeque<ShipMission> {

    let mut rng = rand::thread_rng();
    // for now: select a base and a commodity at random
    let pickup_base_id = bases.iter().choose(&mut rng).unwrap().0;
    let dropoff_base_id = bases.iter().filter(|(id,_)| *id != pickup_base_id).choose(&mut rng).unwrap().0;
    let commodity = rng.gen_range(0..=2);
    let mut missions = VecDeque::new();
    
    // TODO: refuel if needed or prudent

    // go to pickup base
    match ship.position {
        Position::BasePosition { base_id } if base_id == *pickup_base_id => { 
            // already at pickup base, no need to go anywhere 
            }
        _ => {
            missions.push_back(ShipMission::GoToBase { base_id: *pickup_base_id });
        }
    }

    // buy and load commodity
    missions.push_back(ShipMission::BuyAndLoadCommodity(commodity));

    // TODO: refuel if needed or prudent
    
    // go to dropoff base
    missions.push_back(ShipMission::GoToBase { base_id: *dropoff_base_id });

    // unload and sell commodity
    missions.push_back(ShipMission::UnloadAndSellCommodity(commodity));

    missions

}

