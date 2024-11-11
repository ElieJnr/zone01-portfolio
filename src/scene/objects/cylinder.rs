use std::rc::Rc;

use super::hit::{HitRecord, Hittable};
use crate::{
    models::{ray::*, vector::*},
    renderer::material::Material,
};

pub struct Cylinder {
    center: Point3,
    radius: f64,
    height: f64,
    material: Rc<dyn Material>,
}

impl Cylinder {
    pub fn new(center: Point3, radius: f64, height: f64, material: Rc<dyn Material>) -> Cylinder {
        Cylinder {
            center,
            radius,
            height,
            material,
        }
    }

    fn hit_disk(&self, r: &Ray, y_level: f64, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let t = (y_level - r.origin().y) / r.direction().y;
        if t < t_min || t > t_max {
            return false;
        }

        let hit_point = r.at(t);

        let dist_xz = (hit_point.x - self.center.x).powi(2) + (hit_point.z - self.center.z).powi(2);
        if dist_xz > self.radius.powi(2) {
            return false;
        }

        rec.t = t;
        rec.p = hit_point;
        let outward_normal = Vec3::new(0.0, if y_level == self.center.y { -1.0 } else { 1.0 }, 0.0);
        rec.set_face_normal(r, outward_normal);
        rec.mat = Some(self.material.clone());
        true
    }
}

impl Hittable for Cylinder {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut hit_anything = false;

        let oc = r.origin() - self.center;
        let a = r.direction().x * r.direction().x + r.direction().z * r.direction().z;
        let half_b = oc.x * r.direction().x + oc.z * r.direction().z;
        let c = oc.x * oc.x + oc.z * oc.z - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;

        if discriminant >= 0.0 {
            let sqrt_d = f64::sqrt(discriminant);

            let mut root = (-half_b - sqrt_d) / a;
            if root < t_min || root > t_max {
                root = (-half_b + sqrt_d) / a;
            }

            if root >= t_min && root <= t_max {
                let hit_point = r.at(root);
                let y_min = self.center.y;
                let y_max = self.center.y + self.height;

                if hit_point.y >= y_min && hit_point.y <= y_max {
                    rec.t = root;
                    rec.p = hit_point;
                    let outward_normal = Vec3::new(
                        hit_point.x - self.center.x,
                        0.0,
                        hit_point.z - self.center.z,
                    )
                    .unit_vector();
                    rec.set_face_normal(r, outward_normal);
                    rec.mat = Some(self.material.clone());
                    hit_anything = true;
                }
            }
        }

        let y_min = self.center.y;
        if self.hit_disk(r, y_min, t_min, t_max, rec) {
            hit_anything = true;
        }

        let y_max = self.center.y + self.height;
        if self.hit_disk(r, y_max, t_min, t_max, rec) {
            hit_anything = true;
        }

        hit_anything
    }
}
