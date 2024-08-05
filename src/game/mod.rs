pub struct Game {
    pub done: bool,
    pub turn: usize,
}

impl Game {
    pub fn new() -> Self {
        Self {
            done: false,
            turn: 0,
        }
    }
}