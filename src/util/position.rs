use serde::Deserialize;

/// The position of an object in the game universe.
/// Position may be x/y coordinates for an independent object,
/// or something may be positioned at a planet named by ID.
#[derive(Debug, Deserialize, PartialEq)]
pub enum Position {
    SpacePosition{x: i64,y: i64},
    PlanetPosition{planet_id: u64},
}

impl Default for Position {
    fn default() -> Self {
        Self::SpacePosition { x: 0, y: 0 }
    }
}