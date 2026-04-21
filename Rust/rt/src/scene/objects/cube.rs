use super::hit::*;
use crate::{
    models::{ray::*, vector::*},
    renderer::material::Material,
};
use std::rc::Rc;

pub struct Cube {
    min: Point3,
    max: Point3,
    material: Rc<dyn Material>,
}

impl Cube {
    pub fn new(min: Point3, max: Point3, material: Rc<dyn Material>) -> Self {
        Self { min, max, material }
    }
    /// Calculates the intersection of an axis-aligned bounding box (AABB) with a ray.
    fn intersect_axis(
        min_bound: f64,
        max_bound: f64,
        ray_origin: f64,
        ray_direction: f64,
        intersection_min: &mut f64,
        intersection_max: &mut f64,
    ) -> bool {
        let inverse_direction = 1.0 / ray_direction;

        // Calculates the intersection start and end points of a ray with given bounds.
        let (mut intersection_start, mut intersection_end) = (
            (min_bound - ray_origin) * inverse_direction,
            (max_bound - ray_origin) * inverse_direction,
        );

        // Swaps the values of `intersection_start` and `intersection_end` if `inverse_direction` is less than 0.0.
        if inverse_direction < 0.0 {
            std::mem::swap(&mut intersection_start, &mut intersection_end);
        }

        //  Updates the values of `intersection_min` and `intersection_max` based on the given `intersection_start` and `intersection_end`.
        *intersection_min = intersection_min.max(intersection_start);
        *intersection_max = intersection_max.min(intersection_end);

        *intersection_max > *intersection_min
    }
    
    // Calculates the normal vector based on the given point and the minimum and maximum values of the x, y, and z coordinates.
    fn calculate_normal(&self, point: &Point3) -> Vec3 {
        // 1e-8 sert a verifier la proximité
        if (point.x - self.min.x).abs() < 1e-8 {
            Vec3::new(-1.0, 0.0, 0.0)
        } else if (point.x - self.max.x).abs() < 1e-8 {
            Vec3::new(1.0, 0.0, 0.0)
        } else if (point.y - self.min.y).abs() < 1e-8 {
            Vec3::new(0.0, -1.0, 0.0)
        } else if (point.y - self.max.y).abs() < 1e-8 {
            Vec3::new(0.0, 1.0, 0.0)
        } else if (point.z - self.min.z).abs() < 1e-8 {
            Vec3::new(0.0, 0.0, -1.0)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        }
    }
}

impl Object for Cube {
    fn hit(&self, ray: &Ray, mut intersection_min: f64, mut intersection_max: f64, hit_record: &mut IntersectionRecord) -> bool {
        let ray_origin = ray.origin();
        let ray_direction = ray.direction();

        // Vérifier les intersections sur chaque axe
        if !Self::intersect_axis(
            self.min.x,
            self.max.x,
            ray_origin.x(),
            ray_direction.x(),
            &mut intersection_min,
            &mut intersection_max,
        ) || !Self::intersect_axis(
            self.min.y,
            self.max.y,
            ray_origin.y(),
            ray_direction.y(),
            &mut intersection_min,
            &mut intersection_max,
        ) || !Self::intersect_axis(
            self.min.z,
            self.max.z,
            ray_origin.z(),
            ray_direction.z(),
            &mut intersection_min,
            &mut intersection_max,
        ) {
            return false;
        }

        hit_record.distance = intersection_min;
        hit_record.intersection_point = ray.at(hit_record.distance);

        // Déterminer la normale en fonction de la position de l'intersection
        let outward_normal = self.calculate_normal(&hit_record.intersection_point);
        hit_record.set_surface_normal_orientation(ray, outward_normal);
        hit_record.material = Some(self.material.clone());
        true
    }
}
