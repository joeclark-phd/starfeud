use serde::Deserialize;

use crate::util::position::Position;


#[derive(Debug, Deserialize, Clone, Default)]
/// A station, colony, or planetary population where cargo and passengers can be loaded/unloaded.
pub struct Base {
    pub id: u64,
    pub name: String,
    pub position: Position,
}