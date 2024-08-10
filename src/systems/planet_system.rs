use bufferbuffer::DoubleBuffer;

use crate::universe::planet::Planet;

/// Implement planetary motion at the beginning of each turn, before ships and other agents make their moves.
pub fn  update_planetbuf(planetbuf: &mut DoubleBuffer<Vec<Planet>>) {

    // Clear the planet buffer and rebuild it completely.  Note: we might optimize in the future by just updating them in place.
    *planetbuf.next() = Vec::new();

    for planet in planetbuf.current().iter() {
        planetbuf.next().push(planet.clone());
    }

}