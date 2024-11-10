use crate::{
    models::{
        ray::Ray,
        vector::{dot, Point3, Vec3},
    },
    renderer::material::Material,
};
use std::rc::Rc;

use super::hit::Hittable;
#[derive(Clone)]
pub struct Plane {
    corner1: Point3,      // Premier coin
    corner2: Point3,      // Deuxième coin
    normal: Vec3,
    mat: Rc<dyn Material>,
}

impl Plane {
    pub fn new(corner1: Point3, corner2: Point3, normal: Vec3, m: Rc<dyn Material>) -> Plane {
        Plane {
            corner1,
            corner2,
            normal,
            mat: m,
        }
    }
}

impl Hittable for Plane {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut super::hit::HitRecord) -> bool {
        let denominator = dot(self.normal, r.direction());
        
        if denominator.abs() < 1e-6 {
            return false; 
        }

        let t = dot(self.corner1 - r.origin(), self.normal) / denominator;
        
        if t < t_min || t > t_max {
            return false;
        }

        let p = r.at(t);

        let min_x = self.corner1.x.min(self.corner2.x);
        let max_x = self.corner1.x.max(self.corner2.x);
        let min_z = self.corner1.z.min(self.corner2.z);
        let max_z = self.corner1.z.max(self.corner2.z);

        if p.x < min_x || p.x > max_x || p.z < min_z || p.z > max_z {
            return false;
        }

        rec.t = t;
        rec.p = p;
        rec.normal = self.normal;
        rec.mat = Some(self.mat.clone());

        true
    }
}
