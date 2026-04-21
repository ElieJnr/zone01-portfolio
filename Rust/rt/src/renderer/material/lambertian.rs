use crate::{
    models::{color::Color, ray::Ray, vector::Vec3},
    scene::objects::hit::IntersectionRecord,
};

use super::Material;

pub struct Lambertian {
    albedo: Color,
}

impl Lambertian {
    pub fn new(albedo: Color) -> Self {
        Self { albedo }
    }
}

impl Material for Lambertian {
    fn scatter(
        &self,
        _r_in: &Ray,
        rec: &IntersectionRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let mut scatter_direction = rec.surface_normal + Vec3::random_in_unit_sphere();

        // Catch degenerate scatter direction
        if scatter_direction.near_zero() {
            scatter_direction = rec.surface_normal;
        }

        *attenuation = self.albedo;
        *scattered = Ray::new(rec.intersection_point, scatter_direction);
        true
    }
}
