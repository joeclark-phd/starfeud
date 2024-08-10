use std::{fs::File, io::{BufRead, BufReader}};

use markov_namegen::CharacterChainGenerator;

#[derive(Debug)]
pub struct Game {
    pub done: bool,
    pub turn: usize,
    ship_name_generator: CharacterChainGenerator,
}

impl Game {
    pub fn initialize() -> Self {
        // TODO: take file name from some kind of menu
        // let file = File::open("resources/scenarios/sim.json").expect("file should open read only");
        // Load the scenario/save from the JSON file.
        // let mut universe: Universe = serde_json::from_reader(file).expect("JSON was not well-formatted");

        // // Certain markers in the JSON are signals to do procedural generation. Now do that.
        // // (Note: later we may want some of this to be "lazy" and only done when needed, not in a big batch.)
        let mut ship_name_generator = Self::create_ship_name_generator();
        // universe = Self::do_procedural_generation(universe, &mut ship_name_generator);

        // Describe the data in the scenario
        // info!("Universe initialized: {:?}",universe);

        Self {
            done: false,
            turn: 0,
            ship_name_generator: ship_name_generator
        }
    }

    fn create_ship_name_generator() -> CharacterChainGenerator {
        let file_path = format!("resources/ship_names.txt");
        let file = File::open(file_path).unwrap();
        let reader = BufReader::new(file);
        let lines = reader.lines().map(|l| l.unwrap());
        CharacterChainGenerator::builder()
            .with_pattern("^[A-Za-z]{4,8}$")
            .train(lines)
            .build()
    }

    // Certain markers in the JSON data of a scenario or saved universe indicate that procedural generation is required.
    // This function reviews the universe data and generates new data when it finds the following tokens:
    // - empty/missing ship name: generate a name
    // fn do_procedural_generation(mut universe: Universe, mut ship_name_generator: &mut CharacterChainGenerator) -> Universe {
    //     {
    //         let mut ships = universe.ships.borrow_mut();
    //         for ship in  ships.iter_mut() {
    //             if ship.name.is_empty() {
    //                 ship.name = ship_name_generator.generate_one().capitalize();
    //             }
    //         }
    //     }
    //     universe
    // }



}