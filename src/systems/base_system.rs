use std::collections::HashMap;

use bufferbuffer::DoubleBuffer;

use crate::universe::base::Base;

/// Update bases (planetary populations, colonies, stations, etc), before ships make their moves.
pub fn  update_basebuf(basebuf: &mut DoubleBuffer<HashMap<u64,Base>>) {

    // Clear the base buffer and rebuild it completely.  Note: we might optimize in the future by just updating them in place.
    *basebuf.next() = HashMap::new();

    for (id,base) in basebuf.current().iter() {
        basebuf.next().insert(*id, base.clone());
    }

}