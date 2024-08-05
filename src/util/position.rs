use serde::Deserialize;

/// The position of an object in the game universe.
/// Position may be x/y coordinates for an independent object,
/// or something may be positioned at a planet named by ID.
#[derive(Debug, Deserialize)]
pub enum Position {
    SpacePosition{x: u64,y: u64},
    PlanetPosition{planet_id: u64},
}

