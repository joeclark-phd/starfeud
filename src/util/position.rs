use serde::Deserialize;

use crate::universe::{base::Base, planet::Planet};

/// The position of an object in the game universe.
/// Position may be x/y coordinates for an independent object,
/// or something may be positioned at a planet named by ID.
#[derive(Debug, Deserialize, PartialEq, Clone)]
pub enum Position {
    SpacePosition{x: i64,y: i64},
    BasePosition{base_id: u64},
    PlanetPosition{planet_id: u64},
}

impl Default for Position {
    fn default() -> Self {
        Self::SpacePosition { x: 0, y: 0 }
    }
}

/// A 'Position' may be given in terms of space (x/y coordinates) but may also be defined in relation to objects in the Universe;
/// for example, a Position may be "at planet 42" and we need to look up the Planet to find the position relative to space.  This
/// method follows the breadcrumbs (recursively if necessary) to get to coordinates for any Position.
pub fn get_xy(position: &Position, planets: &Vec<Planet>, bases: &Vec<Base>) -> (i64, i64) {
    match position {
        Position::SpacePosition{x,y} => (*x,*y),
        Position::BasePosition{ base_id } => {
            let my_base = bases.iter().find(|b| b.id==*base_id).expect("Position is at a base that doesn't exist.");
            get_xy(&my_base.position, planets, bases)
        }
        Position::PlanetPosition { planet_id } => {
            let my_planet = planets.iter().find(|p| p.id==*planet_id).expect("Position is at a planet that doesn't exist.");
            get_xy(&my_planet.position, planets, bases)
        }
    }
}

/// Get the linear distance (in "units") between two Positions.
pub fn get_distance_between_positions(from_position: &Position, to_position: &Position, planets: &Vec<Planet>, bases: &Vec<Base>) -> f64 {
    let (from_x, from_y) = get_xy(from_position, planets, bases);
    let (to_x, to_y) = get_xy(to_position, planets, bases);
    f64::sqrt(((to_x-from_x) as f64).powi(2) + ((to_y-from_y) as f64).powi(2))
}

/// Get a new Position at a given distance along a path from one Position to another.
pub fn get_position_between_positions(from_position: &Position, to_position: &Position, travel_distance: &f64, planets: &Vec<Planet>, bases: &Vec<Base>) -> Position {
    let total_distance = get_distance_between_positions(from_position, to_position, planets, bases);
    let scaling_factor = travel_distance/total_distance;
    let (from_x, from_y) = get_xy(from_position, planets, bases);
    let (to_x, to_y) = get_xy(to_position, planets, bases);
    let change_x = ((to_x-from_x) as f64) * scaling_factor;
    let change_y = ((to_y-from_y) as f64) * scaling_factor;
    Position::SpacePosition { x: from_x + (change_x as i64), y: from_y + (change_y as i64) }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::universe::planet::Planet;


    #[test]
    /// A 'Position' can be relative to space (x/y coordinates) and not dependent on other objects.  Make sure we get the correct coordinates from it.
    fn get_xy_correctly_gets_space_position() {
        let planets: Vec<Planet> = Vec::new();
        let bases: Vec<Base> = Vec::new();
        assert_eq!( (-50,100), get_xy(&Position::SpacePosition{x:-50, y:100}, &planets, &bases) );
    }

    #[test]
    /// A 'Position' can be "at a planet".  Test that we get the coordinates of the planet when we look up this sort of position.
    fn get_xy_correctly_gets_planet_position() {
        let planets = vec![Planet{id: 42, position: Position::SpacePosition { x: 99, y: -77 }, ..Default::default()}];
        let bases: Vec<Base> = Vec::new();
        assert_eq!( (99,-77), get_xy(&Position::PlanetPosition { planet_id: 42 }, &planets, &bases) );
    }

    #[test]
    /// A 'Position' can be "at a base" which is "at a planet".  Test that we get the coordinates right when we look up this sort of position.
    fn get_xy_correctly_gets_base_position() {
        let planets = vec![Planet{id: 42, position: Position::SpacePosition { x: 99, y: -77 }, ..Default::default()}];
        let bases: Vec<Base> = vec![Base{id:9, position: Position::PlanetPosition { planet_id: 42 }, ..Default::default()}];
        assert_eq!( (99,-77), get_xy(&Position::BasePosition { base_id: 9 }, &planets, &bases) );
    }

    #[test]
    /// I don't know why a planet would be located at another planet but I just wanted to test if get_xy would work with recursive PlanetPositions.
    fn get_xy_correctly_gets_planet_position_with_recursion() {
        let planets = vec![
            Planet{id: 42, position: Position::PlanetPosition { planet_id: 7 }, ..Default::default()},
            Planet{id: 7, position: Position::SpacePosition { x: 99, y: -77 }, ..Default::default()},
        ];
        let bases: Vec<Base> = Vec::new();
        assert_eq!( (99,-77), get_xy(&Position::PlanetPosition { planet_id: 42 }, &planets, &bases) );
    }

    #[test]
    /// Tests that we use the Pythagorean theorem to find the distance between space coordinates.
    fn get_distance_between_space_positions() {
        let planets: Vec<Planet> = Vec::new();
        let bases: Vec<Base> = Vec::new();
        let first_position = Position::SpacePosition { x: 0, y: 0 };
        let second_position = Position::SpacePosition { x: 3, y: 4 };
        assert_eq!(5.0, get_distance_between_positions(&first_position, &second_position, &planets, &bases));
    }

    #[test]
    /// Tests that we translate a PlanetPosition to a space position in order to find the distance between space coordinates.
    fn get_distance_between_space_position_and_planet_position() {
        let planets = vec![Planet{id: 42, position: Position::SpacePosition { x: 4, y: 3 }, ..Default::default()}];
        let bases: Vec<Base> = Vec::new();
        let first_position = Position::SpacePosition { x: 0, y: 0 };
        let second_position = Position::PlanetPosition { planet_id: 42 };
        assert_eq!(5.0, get_distance_between_positions(&first_position, &second_position, &planets, &bases));
    }

    #[test]
    /// Tests that we use the Pythagorean theorem to find the distance between space coordinates.
    fn test_get_position_between_positions() {
        let planets: Vec<Planet> = Vec::new();
        let bases: Vec<Base> = Vec::new();
        let first_position = Position::SpacePosition { x: 0, y: 0 };
        let second_position = Position::SpacePosition { x: 30, y: 40 };
        assert_eq!(Position::SpacePosition { x: 15, y: 20 }, get_position_between_positions(&first_position, &second_position, &25.0, &planets, &bases));
    }


}