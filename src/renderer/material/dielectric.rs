use crate::{models::{color::Color, ray::Ray, vector::{self, Vec3}}, scene::objects::hit::IntersectionRecord};

use super::Material;

pub struct Dielectric {
    ir: f64, // Index of refraction
}
 
impl Dielectric {
    pub fn new(index_of_refraction: f64) -> Dielectric {
        Dielectric {
            ir: index_of_refraction,
        }
    }
}
 
impl Material for Dielectric {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &IntersectionRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let refraction_ratio = if rec.is_front_face {
            1.0 / self.ir
        } else {
            self.ir
        };
 
        let unit_direction = Vec3::unit_vector(r_in.direction());
        let cos_theta = f64::min(vector::dot(-unit_direction, rec.surface_normal), 1.0);
        let sin_theta = f64::sqrt(1.0 - cos_theta * cos_theta);
 
        let cannot_refract = refraction_ratio * sin_theta > 1.0;
        let direction = if cannot_refract {
            Vec3::reflect(unit_direction, rec.surface_normal)
        } else {
            Vec3::refract(unit_direction, rec.surface_normal, refraction_ratio)
        };
 
        *attenuation = Color::new(0.9, 0.9, 1.0);
        *scattered = Ray::new(rec.intersection_point, direction);
        true
    }
}
