use std::sync::mpsc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread::sleep;
use std::time::{Duration, Instant};
use std::thread;
use console::Term;
use game::universe::Universe;
use game::Game;
use log::{debug, trace};
use game::universe::ship::{Ship, ShipMission};
use util::position::Position;

mod game;
mod util;

const MS_PER_TICK: u64 = 50;

/// Launches the simulation's main "game loop".
fn main() {

    // initialize logging
    env_logger::builder().filter_level(log::LevelFilter::Debug).init();

    // the thread that receives keyboard input
    let stdin_channel = spawn_stdin_channel();

    // TODO: first give the user a menu where they can choose to create a new game or load one from disk
    let mut game: Game = Game::initialize();

    debug!("About to start game loop.");

    println!("Launching game.  Press 'q' to quit.");

    // Main game loop.  Pace is set by MS_PER_TICK, so the simulation can't run too fast, but it could run too slow.
    while !game.done {
        game.turn += 1;
        let start = Instant::now();
        
        process_input(&stdin_channel, &mut game);
        if game.done {break;}

        update(&game);
        update_ships(&game);
        render();

        sleep(start + Duration::from_millis(MS_PER_TICK) - Instant::now());
    }
}

fn process_input(stdin_channel: &Receiver<char>, game: &mut Game) {
    match stdin_channel.try_recv() {
        Ok(key) => {
            trace!("Received character '{}'.", key);
            // TODO: pass keypresses to the game state or window that's open
            if key=='q' {
                debug!("Quitting game at tick {}.", game.turn);
                game.done = true;
            }
        },
        Err(TryRecvError::Empty) => (),
        Err(TryRecvError::Disconnected) => panic!("Input channel disconnected."),
    }
}

fn update(game: &Game) {
    if game.turn%10==0 {
        debug!("Tick {}.", game.turn);
    }
}

/// Iterate over all ships, and update them according to their current "mission".
fn update_ships(game: &Game) {
    let mut ships = game.universe.ships.borrow_mut();

    for ship in ships.iter_mut() {
        trace!("Ship {} is at position {:?} and doing mission {:?}", ship.name, ship.position, ship.mission);
        match ship.mission {
            ShipMission::Idle => {
                debug!("Ship {}:{} is Idle and will head to planet 1.", ship.id, ship.name);
                ship.mission = ShipMission::GoToPlanet{planet_id: 1}
            },
            ShipMission::GoToPlanet{planet_id} => {
                // get distance to planet
                let planet = game.universe.planets.iter().find(|&x| x.id==planet_id).expect("Destination planet does not exist");
                let distance_from_planet = game.universe.get_distance_between_positions(&ship.position, &planet.position);
                if(distance_from_planet <= ship.speed) {
                    debug!("Ship {}:{} has arrived at Planet {} and will set course for planet {}.", ship.id, ship.name, planet_id, (planet_id+1)%3);
                    // if less than ship speed, arrive at planet
                    ship.position = Position::PlanetPosition{planet_id};
                    // now that we've arrived, go to the next planet in the list
                    // TODO: create an "AI" system to decide where to go next
                    ship.mission = ShipMission::GoToPlanet { planet_id: (planet_id+1)%3 }
                } else {
                    // otherwise, find a position along the path and set position there
                    ship.position = game.universe.get_position_between_positions(&ship.position, &planet.position, &ship.speed);
                }
            }
        }
    }


}

fn render() {
    // do nothing
}

fn spawn_stdin_channel() -> Receiver<char> {
    let (tx,rx) = mpsc::channel::<char>();
    // 'Term' from the console crate allows us to read single characters.
    let term = Term::stdout();
    thread::spawn(move || loop {
        let _ = tx.send(term.read_char().unwrap());
    });
    rx
}