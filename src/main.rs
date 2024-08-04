use std::{thread::sleep, time::{Duration, Instant}};

use gamestate::GameState;

mod gamestate;

const MS_PER_TICK: u64 = 50;

/// Launches the simulation's main "game loop".
fn main() {

    // The current tick number and 'done' indicator are the whole mutable game state
    let mut game_state: GameState = GameState::new();


    // Main game loop.  Pace is set by MS_PER_TICK, so the simulation can't run too fast, but it could run too slow.
    while !game_state.done {
        game_state.turn += 1;
        let start = Instant::now();
        
        process_input();
        update(&mut game_state);
        render();

        sleep(start + Duration::from_millis(MS_PER_TICK) - Instant::now());
    }
}

fn process_input() {
    // TODO: implement a "quit" button
}

fn update(game_state: &mut GameState) {
    println!("tick {}",game_state.turn);
    if game_state.turn==20 {
        game_state.done = true;
    }
}

fn render() {
    // do nothing
}