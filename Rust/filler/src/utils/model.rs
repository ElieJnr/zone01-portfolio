#[derive(Debug)]
pub struct Player {
    pub player: String,
    pub anfield_size: (i32, i32),
    pub anfield: Vec<Vec<String>>,
    pub piece: Vec<Vec<String>>,
    pub piece_size: (i32, i32),
}

impl Player {
    pub fn new() -> Self {
        Player {
            player: String::new(),
            anfield_size: (0, 0),
            anfield: vec![],
            piece: vec![],
            piece_size: (0, 0),
        }
    }
}
