use serde::Deserialize;

use crate::util::position::Position;

#[derive(Debug, Deserialize, Default, Clone)]
pub enum PlanetType {
    #[default]
    Rocky,
    GasGiant,
}

#[derive(Debug, Deserialize, Default, Clone)]
/// An object such as a planet in the universe.
/// Ships can be located at planets (i.e. in orbit) and Bases can be built on them.
pub struct Planet {
    pub id: u64,
    pub name: String,
    pub position: Position,
    pub planet_type: PlanetType,
}