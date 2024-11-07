pub struct Cube {
    pub width: f64,
    pub height: f64,
    pub depth: f64,
}


impl Cube {
    pub fn new(width: f64, height:f64, depth:f64) -> Self{
        Self { width, height, depth }
    }

    pub fn volume(&self) -> f64 {
        self.width * self.height * self.depth
    }
}

