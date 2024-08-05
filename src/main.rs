use std::sync::mpsc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread::sleep;
use std::time::{Duration, Instant};
use std::thread;
use console::Term;
use gamestate::GameState;
use log::{debug, trace};

mod gamestate;

const MS_PER_TICK: u64 = 50;

/// Launches the simulation's main "game loop".
fn main() {

    // initialize logging
    env_logger::builder().filter_level(log::LevelFilter::Trace).init();

    // the thread that receives keyboard input
    let stdin_channel = spawn_stdin_channel();

    // The current tick number and 'done' indicator are the whole mutable game state
    let mut game_state: GameState = GameState::new();

    debug!("About to start game loop.");

    println!("Launching game.  Press 'q' to quit.");

    // Main game loop.  Pace is set by MS_PER_TICK, so the simulation can't run too fast, but it could run too slow.
    while !game_state.done {
        game_state.turn += 1;
        let start = Instant::now();
        
        process_input(&stdin_channel, &mut game_state);
        update(&mut game_state);
        render();

        sleep(start + Duration::from_millis(MS_PER_TICK) - Instant::now());
    }
}

fn process_input(stdin_channel: &Receiver<char>, game_state: &mut GameState) {
    match stdin_channel.try_recv() {
        Ok(key) => {
            trace!("Received character '{}'.", key);
            // TODO: pass keypresses to the game state or window that's open
            if key=='q' {
                debug!("Received command to quit game.");
                game_state.done = true;
            }
        },
        Err(TryRecvError::Empty) => (),
        Err(TryRecvError::Disconnected) => panic!("Input channel disconnected."),
    }
}

fn update(game_state: &mut GameState) {
    if game_state.turn%100==0 {
        trace!("Tick {}.", game_state.turn);
    }
}

fn render() {
    // do nothing
}

fn spawn_stdin_channel() -> Receiver<char> {
    let (tx,rx) = mpsc::channel::<char>();
    thread::spawn(move || loop {
        // 'Term' from the console crate allows us to read single characters.
        let term = Term::stdout();
        let input = term.read_char().unwrap();
        tx.send(input);
    });
    rx
}