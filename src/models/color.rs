#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

impl Color {
    pub fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }

    pub fn intensity(&self, degre: f64) -> Color {
        Color {
            r: (self.r * degre).clamp(0.0, 1.0),
            g: (self.g * degre).clamp(0.0, 1.0),
            b: (self.b * degre).clamp(0.0, 1.0),
        }
    }

    pub fn to_ppm(&self) -> String {
        let r = (self.r * 255.0).round() as u8;
        let g = (self.g * 255.0).round() as u8;
        let b = (self.b * 255.0).round() as u8;
        format!("{} {} {}", r, g, b)
    }
}







