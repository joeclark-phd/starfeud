use std::{thread::sleep, time::{Duration, Instant}};

const MS_PER_TICK: u64 = 50;

/// Launches the simulation's main "game loop".
fn main() {

    // The current tick number and 'done' indicator are the whole mutable game state
    let mut tick: usize = 0;
    let mut done = false;

    // Main game loop.  Pace is set by MS_PER_TICK, so the simulation can't run too fast, but it could run too slow.
    while !done {
        tick += 1;
        let start = Instant::now();
        
        process_input();
        update(&mut done, &tick);
        render();

        sleep(start + Duration::from_millis(MS_PER_TICK) - Instant::now());
    }
}

fn process_input() {
    // do nothing
}

fn update(done: &mut bool, tick: &usize) {
    println!("tick");
    if(*tick==20) {
        *done = true;
    }
}

fn render() {
    // do nothing
}