use std::collections::HashMap;

use bufferbuffer::DoubleBuffer;

use crate::universe::planet::Planet;

/// Implement planetary motion at the beginning of each turn, before ships and other agents make their moves.
pub fn  update_planetbuf(planetbuf: &mut DoubleBuffer<HashMap<usize,Planet>>) {

    // Clear the planet buffer and rebuild it completely.  Note: we might optimize in the future by just updating them in place.
    *planetbuf.next() = HashMap::new();

    for (id,planet) in planetbuf.current().iter() {

        // TODO: move the planet

        // TODO: Planets have a given number of land_sectors.  "Bases" or populations can claim or buy more sectors as their needs grow.  Sectors are like containers
        //       for population, industry, or agriculture, so a base will grow as needed to contain the people, factories, and farms they have on the planet.
        //       In this system, we update the number of sectors claimed/available so that "bases" can make decisions about land in the base_system.

        planetbuf.next().insert(*id, planet.clone());
    }

}