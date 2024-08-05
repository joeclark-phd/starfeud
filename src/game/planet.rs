use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Planet {
    pub name: String,
}