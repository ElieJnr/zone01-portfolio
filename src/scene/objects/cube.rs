use std::rc::Rc;

use crate::{models::{ray::*, vector::*}, renderer::material::Material};

use super::hit::{HitRecord, Hittable};

pub struct Cube {
    min: Point3,
    max: Point3,
    material: Rc<dyn Material>,
}

impl Cube {
    pub fn new(min: Point3, max: Point3, material: Rc<dyn Material>) -> Cube {
        Cube { min, max, material }
    }
}

impl Hittable for Cube {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut t_min = t_min;
        let mut t_max = t_max;

        // Iterate over the x, y, z axes to calculate intersections
        for i in 0..3 {
            let inv_d = 1.0 / match i {
                0 => r.direction().x(),
                1 => r.direction().y(),
                _ => r.direction().z(),
            };
            let mut t0 = match i {
                0 => (self.min.x - r.origin().x()) * inv_d,
                1 => (self.min.y - r.origin().y()) * inv_d,
                _ => (self.min.z - r.origin().z()) * inv_d,
            };
            let mut t1 = match i {
                0 => (self.max.x - r.origin().x()) * inv_d,
                1 => (self.max.y - r.origin().y()) * inv_d,
                _ => (self.max.z - r.origin().z()) * inv_d,
            };
        
            if inv_d < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
            }
        
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
        
            if t_max <= t_min {
                return false;
            }
        }
        

        rec.t = t_min;
        rec.p = r.at(rec.t);

        // Calculate outward normal based on which axis the intersection happened on
        let outward_normal = if (rec.p.x - self.min.x).abs() < 1e-8 {
            Vec3::new(-1.0, 0.0, 0.0)
        } else if (rec.p.x - self.max.x).abs() < 1e-8 {
            Vec3::new(1.0, 0.0, 0.0)
        } else if (rec.p.y - self.min.y).abs() < 1e-8 {
            Vec3::new(0.0, -1.0, 0.0)
        } else if (rec.p.y - self.max.y).abs() < 1e-8 {
            Vec3::new(0.0, 1.0, 0.0)
        } else if (rec.p.z - self.min.z).abs() < 1e-8 {
            Vec3::new(0.0, 0.0, -1.0)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        };

        rec.set_face_normal(r, outward_normal);
        rec.mat = Some(self.material.clone());
        true
    }
}
