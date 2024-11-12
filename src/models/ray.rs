use crate::scene::light::Light;
use crate::scene::objects::hit::{IntersectionRecord, Object};
use crate::utils::constants;

use super::vector::{Point3, Vec3};
use super::color::*;
/// `Ray` represents a ray in 3D space.
#[derive(Default)]
pub struct Ray {
    origin: Point3,
    direction: Vec3,
}

impl Ray {
    // constructeur de ray
    pub fn new(origin: Point3, direction: Vec3) -> Ray {
        Ray { origin, direction }
    }

    // getter origin
    pub fn origin(&self) -> Point3 {
        self.origin
    }

    // getter origin
    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    /// Calculates the point on the line at a given parameter value.
    pub fn at(&self, t: f64) -> Point3 {
        self.origin + t * self.direction
    }

    pub fn ray_color(&self, object: &dyn Object, light: &Light, depth: i32) -> Color {
        // If we've exceeded the ray bounce limit, no more light is gathered
        if depth <= 0 {
            return Color::default();
        }
        let mut rec = IntersectionRecord::new();

        // Check if the ray hits any object in the world
        if object.hit(self, 0.001, constants::INFINITY, &mut rec) {
            let mut attenuation = Color::default();
            let mut scattered = Ray::default();

            // Calculate the light color at the hit point
            let light_color = light.diffuse(rec.intersection_point, rec.surface_normal);

            // Ombres
            // Calculate the direction of the light for shadow calculation
            let light_dir = (light.position - rec.intersection_point).unit_vector();
            let shadow_ray = Ray::new(rec.intersection_point, light_dir);

            // Check if the shadow ray hits any object in the world
            let shadow_hit = object.hit(&shadow_ray, 0.001, constants::INFINITY, &mut rec);

            // Check if the material scatters the ray and if there is no shadow
            if rec
                .material
                .as_ref()
                .unwrap()
                .scatter(self, &rec, &mut attenuation, &mut scattered)
                && !shadow_hit
            {
                // Recursively calculate the color of the scattered ray
                return attenuation * light_color * scattered.ray_color(object, light, depth - 1);
            }

            // If in shadow, return black color
            return Color::new(0.0, 0.0, 0.0);
        }

        // If the ray does not hit anything, return the background color
        let unit_direction = self.direction().unit_vector();
        let t = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - t) * Color::new(1.0, 1.0, 1.0) + t * Color::new(0.5, 0.7, 1.0)
    }
}
