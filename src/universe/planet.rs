use serde::Deserialize;

use crate::util::position::Position;

#[derive(Debug, Deserialize, Default, Clone)]
pub enum PlanetType {
    #[default]
    /// rocky planet having a life-supporting atmosphere
    Terran,
    /// rocky planet lacking a life-supporting atmosphere 
    Rocky,
    GasGiant,
}

#[derive(Debug, Deserialize, Default, Clone)]
/// An object such as a planet in the universe.
/// Ships can be located at planets (i.e. in orbit) and Bases can be built on them.
pub struct Planet {
    pub name: String,
    pub position: Position,
    pub planet_type: PlanetType,
    pub land_sectors: u64,
    pub bases: Vec<usize>
}