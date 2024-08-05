use planet::Planet;
use serde::Deserialize;
use ship::Ship;

pub mod planet;
pub mod ship;

#[derive(Debug, Deserialize)]
pub struct Universe {
    pub planets: Vec<Planet>,
    pub ships: Vec<Ship>,
}