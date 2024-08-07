use std::cell::RefCell;

use planet::Planet;
use serde::Deserialize;
use ship::Ship;

use crate::util::position::Position;

pub mod planet;
pub mod ship;

#[derive(Debug, Deserialize, Default)]
pub struct Universe {
    pub planets: Vec<Planet>,
    pub ships: RefCell<Vec<Ship>>, // RefCell allows us to borrow just ships as mutable while leaving the rest of the universe immutable
    pub ship_name_source: String,
}

impl Universe {

    /// A 'Position' may be given in terms of space (x/y coordinates) but may also be defined in relation to objects in the Universe;
    /// for example, a Position may be "at planet 42" and we need to look up the Planet to find the position relative to space.  This
    /// method follows the breadcrumbs (recursively if necessary) to get to coordinates for any Position.
    pub fn get_xy(&self, position: &Position) -> (i64, i64) {
        match position {
            Position::SpacePosition{x,y} => (*x,*y),
            Position::PlanetPosition { planet_id } => {
                let planets = &self.planets;
                let my_planet = planets.iter().find(|p| p.id==*planet_id).expect("Position is at a planet that doesn't exist.");
                self.get_xy(&my_planet.position)
            }
        }
    }

    /// Get the linear distance (in "units") between two Positions.
    pub fn get_distance_between_positions(&self, from_position: &Position, to_position: &Position) -> f64 {
        let (from_x, from_y) = self.get_xy(from_position);
        let (to_x, to_y) = self.get_xy(to_position);
        f64::sqrt(((to_x-from_x) as f64).powi(2) + ((to_y-from_y) as f64).powi(2))
    }

    /// Get a new Position at a given distance along a path from one Position to another.
    pub fn get_position_between_positions(&self, from_position: &Position, to_position: &Position, travel_distance: &f64) -> Position {
        let total_distance = self.get_distance_between_positions(from_position, to_position);
        let scaling_factor = travel_distance/total_distance;
        let (from_x, from_y) = self.get_xy(from_position);
        let (to_x, to_y) = self.get_xy(to_position);
        let change_x = ((to_x-from_x) as f64) * scaling_factor;
        let change_y = ((to_y-from_y) as f64) * scaling_factor;
        Position::SpacePosition { x: from_x + (change_x as i64), y: from_y + (change_y as i64) }
    }

}



#[cfg(test)]
mod tests {
    use crate::game::universe::Universe;
    use crate::Position;

    use super::planet::Planet;

    #[test]
    /// A 'Position' can be relative to space (x/y coordinates) and not dependent on other objects.  Make sure we get the correct coordinates from it.
    fn get_xy_correctly_gets_space_position() {
        let universe: Universe = Universe::default();
        assert_eq!( (-50,100), universe.get_xy(&Position::SpacePosition{x:-50, y:100}) );
    }

    #[test]
    /// A 'Position' can be "at a planet".  Test that we get the coordinates of the planet when we look up this sort of position.
    fn get_xy_correctly_gets_planet_position() {
        let universe: Universe = Universe{
            planets: vec![Planet{id: 42, position: Position::SpacePosition { x: 99, y: -77 }, ..Default::default()}],
            ..Default::default()
        };
        assert_eq!( (99,-77), universe.get_xy(&Position::PlanetPosition { planet_id: 42 }) );
    }

    #[test]
    /// I don't know why a planet would be located at another planet but I just wanted to test if get_xy would work with recursive PlanetPositions.
    fn get_xy_correctly_gets_planet_position_with_recursion() {
        let universe: Universe = Universe{
            planets: vec![
                Planet{id: 42, position: Position::PlanetPosition { planet_id: 7 }, ..Default::default()},
                Planet{id: 7, position: Position::SpacePosition { x: 99, y: -77 }, ..Default::default()},
                ],
            ..Default::default()
        };
        assert_eq!( (99,-77), universe.get_xy(&Position::PlanetPosition { planet_id: 42 }) );
    }

    #[test]
    /// Tests that we use the Pythagorean theorem to find the distance between space coordinates.
    fn get_distance_between_space_positions() {
        let universe: Universe = Universe::default();
        let first_position = Position::SpacePosition { x: 0, y: 0 };
        let second_position = Position::SpacePosition { x: 3, y: 4 };
        assert_eq!(5.0, universe.get_distance_between_positions(&first_position, &second_position));
    }

    #[test]
    /// Tests that we translate a PlanetPosition to a space position in order to find the distance between space coordinates.
    fn get_distance_between_space_position_and_planet_position() {
        let universe: Universe = Universe{
            planets: vec![Planet{id: 42, position: Position::SpacePosition { x: 4, y: 3 }, ..Default::default()}],
            ..Default::default()
        };
        let first_position = Position::SpacePosition { x: 0, y: 0 };
        let second_position = Position::PlanetPosition { planet_id: 42 };
        assert_eq!(5.0, universe.get_distance_between_positions(&first_position, &second_position));
    }

    #[test]
    /// Tests that we use the Pythagorean theorem to find the distance between space coordinates.
    fn test_get_position_between_positions() {
        let universe: Universe = Universe::default();
        let first_position = Position::SpacePosition { x: 0, y: 0 };
        let second_position = Position::SpacePosition { x: 30, y: 40 };
        assert_eq!(Position::SpacePosition { x: 15, y: 20 }, universe.get_position_between_positions(&first_position, &second_position, &25.0));
    }


}