use serde::Deserialize;

use crate::util::position::Position;

#[derive(Debug, Deserialize)]
enum PlanetType {
    Rocky,
    GasGiant,
}

#[derive(Debug, Deserialize)]
pub struct Planet {
    pub id: u64,
    pub name: String,
    pub position: Position,
    pub population: u64,
    pub planet_type: PlanetType,
}