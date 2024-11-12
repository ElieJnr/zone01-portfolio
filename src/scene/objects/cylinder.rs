use super::hit::{IntersectionRecord, Object};
use crate::{
    models::{ray::*, vector::*},
    renderer::material::Material,
};
use std::rc::Rc;

pub struct Cylinder {
    center: Point3,
    radius: f64,
    height: f64,
    material: Rc<dyn Material>,
}

impl Cylinder {
    pub fn new(center: Point3, radius: f64, height: f64, material: Rc<dyn Material>) -> Self {
        Cylinder {
            center,
            radius,
            height,
            material,
        }
    }

    /// Calculates the discriminant for a given ray and sphere.
    fn calculate_discriminant(&self, ray: &Ray) -> f64 {
        let ray_to_center = ray.origin() - self.center;

        // Calcul de la direction du rayon dans le plan XZ uniquement.
        let direction_xz = ray.direction().x.powi(2) + ray.direction().z.powi(2);

        // Projection du vecteur `ray_to_center` sur la direction du rayon dans le plan XZ.
        let projection = ray_to_center.x * ray.direction().x + ray_to_center.z * ray.direction().z;

        // Calcul de l'écart par rapport au centre du cylindre dans le plan XZ,
        // en tenant compte du rayon du cylindre.
        let offset = ray_to_center.x.powi(2) + ray_to_center.z.powi(2) - self.radius.powi(2);

        // Calcul du discriminant pour l'intersection du rayon avec le cylindre.
        // Un discriminant positif indique une intersection potentielle.
        projection.powi(2) - direction_xz * offset
    }

    /// Calculates the roots of a quadratic equation based on the given discriminant.
    fn calculate_roots(&self, ray: &Ray, discriminant: f64) -> Option<(f64, f64)> {
        if discriminant < 0.0 {
            return None;
        }

        let sqrt_discriminant = f64::sqrt(discriminant);

        // Le dénominateur est la composante directionnelle du rayon dans le plan XZ.
        let denominator = ray.direction().x.powi(2) + ray.direction().z.powi(2);

        let projection = (ray.origin() - self.center).x * ray.direction().x
            + (ray.origin() - self.center).z * ray.direction().z;

        let root1 = (-projection - sqrt_discriminant) / denominator;

        let root2 = (-projection + sqrt_discriminant) / denominator;

        // Retourne les deux racines en tant que tuple.
        Some((root1, root2))
    }

    /// Determines whether the given hit point is within the bounds of the object.
    fn is_within_bounds(&self, hit_point: &Point3) -> bool {
        let min_y = self.center.y;
        let max_y = self.center.y + self.height;
        (hit_point.y >= min_y - 1e-6) && (hit_point.y <= max_y + 1e-6)
    }

    /// Calculates if a ray hits the side of an object within a given range of t values.
    fn hit_side(&self, ray: &Ray, t_min: f64, t_max: f64, hit_record: &mut IntersectionRecord) -> bool {
        let discriminant = self.calculate_discriminant(ray);

        if let Some((root1, root2)) = self.calculate_roots(ray, discriminant) {
            let root = if root1 >= t_min && root1 <= t_max {
                root1
            } else {
                root2
            };
            if root < t_min || root > t_max {
                return false;
            }

            let hit_point = ray.at(root);

            if self.is_within_bounds(&hit_point) {
                hit_record.distance = root;
                hit_record.intersection_point = hit_point;
                let outward_normal = Vec3::new(
                    hit_point.x - self.center.x,
                    0.0,
                    hit_point.z - self.center.z,
                )
                .unit_vector();
                hit_record.set_surface_normal_orientation(ray, outward_normal);
                hit_record.material = Some(self.material.clone());
                return true;
            }
        }

        false
    }

    /// Determines if a ray intersects with the cap of a shape.
    fn hit_cap(
        &self,
        ray: &Ray,
        cap_y: f64,
        t_min: f64,
        t_max: f64,
        hit_record: &mut IntersectionRecord,
    ) -> bool {
        let t = (cap_y - ray.origin().y) / ray.direction().y;
        if t < t_min || t > t_max {
            return false;
        }

        let hit_point = ray.at(t);
        let distance_xz =
            (hit_point.x - self.center.x).powi(2) + (hit_point.z - self.center.z).powi(2);
        if distance_xz > self.radius.powi(2) + 1e-6 {
            return false;
        }

        hit_record.distance = t;
        hit_record.intersection_point = hit_point;
        let outward_normal = Vec3::new(0.0, if cap_y == self.center.y { -1.0 } else { 1.0 }, 0.0);
        hit_record.set_surface_normal_orientation(ray, outward_normal);
        hit_record.material = Some(self.material.clone());
        true
    }
}

impl Object for Cylinder {
    /// Checks if the given ray intersects with the object and updates the hit record accordingly.
    /// Returns true if there is an intersection, false otherwise.
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, hit_record: &mut IntersectionRecord) -> bool {
        if self.hit_side(ray, t_min, t_max, hit_record) {
            return true;
        }

        let bottom_cap_y = self.center.y;
        if self.hit_cap(ray, bottom_cap_y, t_min, t_max, hit_record) {
            return true;
        }

        let top_cap_y = self.center.y + self.height;
        self.hit_cap(ray, top_cap_y, t_min, t_max, hit_record)
    }
}
