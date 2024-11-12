use std::rc::Rc;
use crate::{models::{ray::*, vector::*}, renderer::material::Material};
use super::hit::{HitRecord, Hittable};

pub struct Cube {
    min: Point3,
    max: Point3,
    material: Rc<dyn Material>,
}

impl Cube {
    pub fn new(min: Point3, max: Point3, material: Rc<dyn Material>) -> Self {
        Self { min, max, material }
    }

    fn intersect_axis(min_bound: f64, max_bound: f64, ray_origin: f64, ray_dir: f64, t_min: &mut f64, t_max: &mut f64) -> bool {
        let inv_d = 1.0 / ray_dir;
        let (mut t0, mut t1) = ((min_bound - ray_origin) * inv_d, (max_bound - ray_origin) * inv_d);

        if inv_d < 0.0 {
            std::mem::swap(&mut t0, &mut t1);
        }

        *t_min = t_min.max(t0);
        *t_max = t_max.min(t1);

        *t_max > *t_min
    }

    fn calculate_normal(&self, point: &Point3) -> Vec3 {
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

impl Hittable for Cube {
    fn hit(&self, r: &Ray, mut t_min: f64, mut t_max: f64, rec: &mut HitRecord) -> bool {
        let origin = r.origin();
        let direction = r.direction();

        // Vérifier les intersections sur chaque axe
        if !Self::intersect_axis(self.min.x, self.max.x, origin.x(), direction.x(), &mut t_min, &mut t_max) ||
           !Self::intersect_axis(self.min.y, self.max.y, origin.y(), direction.y(), &mut t_min, &mut t_max) ||
           !Self::intersect_axis(self.min.z, self.max.z, origin.z(), direction.z(), &mut t_min, &mut t_max) {
            return false;
        }

        rec.t = t_min;
        rec.p = r.at(rec.t);

        // Déterminer la normale en fonction de la position de l'intersection
        let outward_normal = self.calculate_normal(&rec.p);
        rec.set_face_normal(r, outward_normal);
        rec.mat = Some(self.material.clone());
        true
    }
}
