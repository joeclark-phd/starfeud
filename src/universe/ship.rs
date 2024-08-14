use std::collections::VecDeque;

use serde::Deserialize;

use crate::util::position::Position;

#[derive(Debug, Deserialize, Clone)]
pub enum ShipMission {
    GoToBase{base_id: u64},
    BuyAndLoadCommodity(u64),
    UnloadAndSellCommodity(u64),
}

#[derive(Debug, Deserialize, Clone)]
pub struct Ship {
    /// The name of the Ship. If blank (the default), the game will generate a random name.
    pub name: String,

    pub position: Position,
    
    /// Distance units per turn
    pub speed: f64, 

    #[serde(default)]
    /// What the ship is currently working on
    pub mission_queue: VecDeque<ShipMission>,

    // TODO: cargo capacity

    // TODO: ship should know what cargo it's carrying, if any
}