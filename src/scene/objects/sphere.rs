use std::rc::Rc;

use crate::{models::{ray::Ray, vector::{Point3, dot}}, renderer::material::Material};
use super::hit::{IntersectionRecord, Object};

pub struct Sphere {
    center: Point3,
    radius: f64,
    material: Rc<dyn Material>,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64, material: Rc<dyn Material>) -> Sphere {
        Sphere {
            center,
            radius,
            material,
        }
    }
}

impl Object for Sphere {
    /// Calcule l'intersection d'un rayon avec la sphère.
    fn hit(&self, ray: &Ray, min_distance: f64, max_distance: f64, intersection_record: &mut IntersectionRecord) -> bool {
        let ray_to_center = ray.origin() - self.center;

        let a = ray.direction().length_squared();
        let half_b = dot(ray_to_center, ray.direction());
        let c = ray_to_center.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;

        if discriminant < 0.0 {
            return false;
        }

        let sqrt_discriminant = f64::sqrt(discriminant);

        // Trouve la racine la plus proche dans la plage acceptable
        let mut intersection_distance = (-half_b - sqrt_discriminant) / a;
        if intersection_distance < min_distance || intersection_distance > max_distance {
            intersection_distance = (-half_b + sqrt_discriminant) / a;
            if intersection_distance < min_distance || intersection_distance > max_distance {
                return false;
            }
        }

        intersection_record.distance = intersection_distance;
        intersection_record.intersection_point = ray.at(intersection_record.distance);

        let outward_normal = (intersection_record.intersection_point - self.center) / self.radius;
        intersection_record.set_surface_normal_orientation(ray, outward_normal);
        intersection_record.material = Some(self.material.clone());

        true
    }
}
