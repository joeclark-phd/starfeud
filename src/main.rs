use std::sync::mpsc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread::sleep;
use std::time::{Duration, Instant};
use std::thread;
use console::Term;
use game::Game;
use log::{debug, trace};
use game::universe::ship::ShipMission;
use util::position::Position;

mod game;
mod util;
mod systems;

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
        systems::ship_system::update_ships(&game);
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