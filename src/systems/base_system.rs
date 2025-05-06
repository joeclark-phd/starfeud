use std::collections::HashMap;

use bufferbuffer::DoubleBuffer;

use crate::{universe::{base::Base, planet::{Planet, PlanetType}}, util::position::Position};

/// Update bases (planetary populations, colonies, stations, etc), before ships make their moves.
pub fn  update_basebuf(basebuf: &mut DoubleBuffer<HashMap<usize,Base>>, planets: &HashMap<usize,Planet>) {

    // Clear the base buffer and rebuild it completely.  Note: we might optimize in the future by just updating them in place.
    *basebuf.next() = HashMap::new();

    for (id,base) in basebuf.current().iter() {

        let mut new_base = base.clone();

        // TODO: Simulate production.
        //       Use population + infrastructure (etc) to determine production of certain commodities.
        // TODO: Simulate a commodities market.
        //       Use population to determine consumption of certain commodities (e.g. food, ore, gas).
        //       Decrement stockpile of those goods.
        new_base.food = base.food.saturating_sub(50);
        new_base.food = base.ore.saturating_sub(50);
        new_base.food = base.gas.saturating_sub(50);
        //       Update expected demand.
        //       Set price as a function of expected demand and current stockpile.

        basebuf.next().insert(*id, new_base);
    }

}