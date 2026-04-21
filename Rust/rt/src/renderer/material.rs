pub mod lambertian;
pub mod metal;
pub mod dielectric;
pub mod uniform;

use crate::{models::{color::Color, ray::Ray}, scene::objects::hit::IntersectionRecord};

pub trait Material {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &IntersectionRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool;
}

