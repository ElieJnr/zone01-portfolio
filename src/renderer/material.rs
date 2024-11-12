pub mod lambertian;
pub mod metal;
pub mod dielectric;
pub mod uniform;

use crate::{models::{color::Color, ray::Ray}, scene::objects::hit::HitRecord};

pub trait Material {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool;
}

