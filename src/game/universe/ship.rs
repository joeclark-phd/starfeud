use serde::Deserialize;

use crate::util::position::Position;

#[derive(Debug, Deserialize)]
pub struct Ship {
    id: u64,
    name: String,
    position: Position
}