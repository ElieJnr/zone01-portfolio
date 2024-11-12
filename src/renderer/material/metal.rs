use crate::{
    models::{
        color::Color,
        ray::Ray,
        vector::{self, Vec3},
    },
    scene::objects::hit::HitRecord,
};

use super::Material;

pub struct Metal {
    albedo: Color,
}

impl Metal {
    pub fn new(a: Color) -> Metal {
        Metal { albedo: a }
    }
}

impl Material for Metal {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let reflected = Vec3::reflect(Vec3::unit_vector(r_in.direction()), rec.normal);

        *attenuation = self.albedo;
        *scattered = Ray::new(rec.p, reflected);
        vector::dot(scattered.direction(), rec.normal) > 0.0
    }
}
