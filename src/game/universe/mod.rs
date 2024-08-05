use planet::Planet;
use serde::Deserialize;

pub mod planet;

#[derive(Debug, Deserialize)]
pub struct Universe {
    pub planets: Vec<Planet>,
}