use serde::Deserialize;

use crate::util::position::Position;

#[derive(Default, Debug, Deserialize, Clone)]
pub enum ShipMission {
    #[default]
    Idle,
    GoToPlanet{planet_id: u64},
}

#[derive(Debug, Deserialize, Clone)]
pub struct Ship {
    pub id: u64,

    #[serde(default)]
    /// The name of the Ship. If blank (the default), the game will generate a random name.
    pub name: String,

    pub position: Position,
    
    /// Distance units per turn
    pub speed: f64, 

    #[serde(default)]
    /// What the ship is currently working on
    pub mission: ShipMission,
}