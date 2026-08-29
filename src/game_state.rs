#[derive(Debug)]
pub enum GameState {
    Exploration,
    InDialog { dialog: String },
}
