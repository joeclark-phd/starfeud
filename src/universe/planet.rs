use serde::Deserialize;

use crate::util::position::Position;

#[derive(Debug, Deserialize, Default, Clone)]
pub enum PlanetType {
    #[default]
    Rocky,
    GasGiant,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct Planet {
    pub id: u64,
    pub name: String,
    pub position: Position,
    pub planet_type: PlanetType,
}