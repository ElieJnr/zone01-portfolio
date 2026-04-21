use crate::models::{color::Color, vector::Vec3};

#[derive(Clone, Copy)]
pub struct Light {
    pub position: Vec3,
    pub color: Color,
    pub intensity: f64,
}

impl Light {
    pub fn diffuse(&self, point: Vec3, normal: Vec3) -> Color {
        let light_dir = (self.position - point).unit_vector();
        let diff = normal.dot(light_dir).max(0.0);
        self.color * diff * self.intensity
    }
}
