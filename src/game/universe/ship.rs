use serde::Deserialize;

use crate::util::position::Position;

#[derive(Default, Debug, Deserialize)]
pub enum ShipMission {
    #[default]
    Idle,
    GoToPlanet{planet_id: u64},
}

#[derive(Debug, Deserialize)]
pub struct Ship {
    pub id: u64,
    pub name: String,
    pub position: Position,
    pub speed: f64, // distance units per turn

    /// What the ship is currently working on
    #[serde(default)]
    pub mission: ShipMission,
}