use std::collections::HashMap;

use bufferbuffer::DoubleBuffer;

use crate::universe::planet::Planet;

/// Implement planetary motion at the beginning of each turn, before ships and other agents make their moves.
pub fn  update_planetbuf(planetbuf: &mut DoubleBuffer<HashMap<u64,Planet>>) {

    // Clear the planet buffer and rebuild it completely.  Note: we might optimize in the future by just updating them in place.
    *planetbuf.next() = HashMap::new();

    for (id,planet) in planetbuf.current().iter() {
        planetbuf.next().insert(*id, planet.clone());
    }

}