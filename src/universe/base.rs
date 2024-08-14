use serde::Deserialize;

use crate::util::position::Position;


#[derive(Debug, Deserialize, Clone, Default)]
/// A station, colony, or planetary population where cargo and passengers can be loaded/unloaded.
pub struct Base {
    pub name: String,
    pub position: Position,
    pub population: u64,

    // Quantities of commodities stored. TODO: replace with a struct
    #[serde(default)]
    pub food: u64,
    #[serde(default)]
    pub ore: u64,
    #[serde(default)]
    pub gas: u64,
}