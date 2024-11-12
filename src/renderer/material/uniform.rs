use crate::{
    models::{color::Color, ray::Ray},
    scene::objects::hit::IntersectionRecord,
};

use super::Material;

pub struct Uniform {
    color: Color,
}
impl Uniform {
    pub fn new(c: Color) -> Uniform {
        Uniform { color: c }
    }
}

impl Material for Uniform {
    fn scatter(
        &self,
        _r_in: &Ray,
        _rec: &IntersectionRecord,
        attenuation: &mut Color,
        _scattered: &mut Ray,
    ) -> bool {
        *attenuation = self.color;
        false
    }
}
