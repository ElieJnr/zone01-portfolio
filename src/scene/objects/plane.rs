use crate::{
    models::{
        ray::Ray,
        vector::{dot, Point3, Vec3},
    },
    renderer::material::Material,
};
use std::rc::Rc;

use super::hit::{IntersectionRecord, Object};

#[derive(Clone)]
pub struct Plane {
    corner_start: Point3,
    corner_end: Point3,
    normal: Vec3,
    material: Rc<dyn Material>,
}

impl Plane {
    pub fn new(
        corner_start: Point3,
        corner_end: Point3,
        normal: Vec3,
        material: Rc<dyn Material>,
    ) -> Plane {
        Plane {
            corner_start,
            corner_end,
            normal,
            material,
        }
    }
}

impl Object for Plane {
    /// Calcule l'intersection d'un rayon avec le plan.
    fn hit(
        &self,
        ray: &Ray,
        min_distance: f64,
        max_distance: f64,
        intersection_record: &mut IntersectionRecord,
    ) -> bool {
        let denominator = dot(self.normal, ray.direction());

        if denominator.abs() < 1e-6 {
            return false;
        }

        let distance_to_plane = dot(self.corner_start - ray.origin(), self.normal) / denominator;

        if distance_to_plane < min_distance || distance_to_plane > max_distance {
            return false;
        }

        let intersection_point = ray.at(distance_to_plane);

        // Définit les bornes du plan (axes x et z) pour vérifier que le point d'intersection est dans les limites.
        let min_x = self.corner_start.x.min(self.corner_end.x);
        let max_x = self.corner_start.x.max(self.corner_end.x);
        let min_z = self.corner_start.z.min(self.corner_end.z);
        let max_z = self.corner_start.z.max(self.corner_end.z);

        if intersection_point.x < min_x
            || intersection_point.x > max_x
            || intersection_point.z < min_z
            || intersection_point.z > max_z
        {
            return false;
        }

        intersection_record.distance = distance_to_plane;
        intersection_record.intersection_point = intersection_point;
        intersection_record.surface_normal = self.normal;
        intersection_record.material = Some(self.material.clone());

        true
    }
}
