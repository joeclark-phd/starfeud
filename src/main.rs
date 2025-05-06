use std::collections::HashMap;
use std::fs::File;
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread::sleep;
use std::time::{Duration, Instant};
use std::thread;
use bufferbuffer::DoubleBuffer;
use console::Term;
use game::Game;
use log::{debug, trace};
use procedural_generation::shipgen::procedurally_complete_ship_data;
use serde_json::Value;
use universe::base::Base;
use universe::planet::{self, Planet};
use universe::ship::Ship;

mod game;
mod universe;
mod util;
mod systems;
mod procedural_generation;


const MS_PER_TICK: u64 = 50;

/// Launches the simulation's main "game loop".
fn main() {

    // initialize logging
    env_logger::builder().filter_level(log::LevelFilter::Debug).init();

    // the thread that receives keyboard input
    let stdin_channel = spawn_stdin_channel();

    let mut game: Game = Game::initialize();

    // Load the scenario/save from the JSON file.
    // TODO: first give the user a menu where they can choose to create a new game or load one from disk
    let file = File::open("resources/scenarios/sim.json").expect("Scenario file couldn't be opened.");
    let mut scenario: Value = serde_json::from_reader(file).expect("JSON was not well formatted.");

    // Initialize the simulation data using a Double Buffer pattern.  Each turn, we build up the "next" game state
    // while keeping the current one immutable, then we switch the buffers in the subsequent turn.
    let mut planetbuf: DoubleBuffer<HashMap<usize,Planet>> = DoubleBuffer::new(
        serde_json::from_value(scenario["planets"].take()).expect("Planet array was not valid."),
        HashMap::new(),
    );
    let mut basebuf: DoubleBuffer<HashMap<usize,Base>> = DoubleBuffer::new(
        serde_json::from_value(scenario["bases"].take()).expect("Base array was not valid."),
        HashMap::new(),
    );
    let mut ships: HashMap<usize,Ship> = serde_json::from_value(scenario["ships"].take()).expect("Ship array was not valid.");
    procedurally_complete_ship_data(&mut ships, &mut game.ship_name_generator);
    let mut shipbuf: DoubleBuffer<HashMap<usize,Ship>> = DoubleBuffer::new(
        ships,
        HashMap::new(),
    );


    debug!("About to start game loop.");

    println!("Launching game.  Press 'q' to quit.");

    // Main game loop.  Pace is set by MS_PER_TICK, so the simulation can't run too fast, but it could run too slow.
    while !game.done {
        let start = Instant::now();
        
        process_input(&stdin_channel, &mut game);
        if game.done {break;}
        if !game.paused {

            update(&game);
            systems::planet_system::update_planetbuf(&mut planetbuf);
            systems::base_system::update_basebuf(&mut basebuf, &planetbuf.next_immut());
            systems::ship_system::update_shipbuf(&mut shipbuf, &planetbuf.next_immut(), &basebuf.next_immut());
            // TODO: read orders off an event queue and process them; these would include interactions between ships and bases so they need multiple mutable buffers
            planetbuf.switch();
            basebuf.switch();
            shipbuf.switch();
            game.turn += 1;

        }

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
            if key=='p' {
                debug!("Game {}paused at tick {}", if game.paused {"un"} else {""}, game.turn);
                game.paused = !game.paused;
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