pub struct GameState {
    pub done: bool,
    pub turn: usize,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            done: false,
            turn: 0,
        }
    }
}