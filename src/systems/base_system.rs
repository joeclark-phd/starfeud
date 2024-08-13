use bufferbuffer::DoubleBuffer;

use crate::universe::base::Base;

/// Update bases (planetary populations, colonies, stations, etc), before ships make their moves.
pub fn  update_basebuf(basebuf: &mut DoubleBuffer<Vec<Base>>) {

    // Clear the base buffer and rebuild it completely.  Note: we might optimize in the future by just updating them in place.
    *basebuf.next() = Vec::new();

    for base in basebuf.current().iter() {
        basebuf.next().push(base.clone());
    }

}