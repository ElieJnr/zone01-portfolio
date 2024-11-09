use crate::{
    models::{
        ray::Ray,
        vector::{dot, Point3, Vec3},
    },
    renderer::material::Material,
};
use std::rc::Rc;

#[derive(Clone)]
pub struct Plane {
    point: Point3,
    normal: Vec3,
    mat: Rc<dyn Material>,
}

impl Plane {
    pub fn new(p: Point3, n: Vec3, m: Rc<dyn Material>) -> Plane {
        Plane {
            point: p,
            normal: n,
            mat: m,
        }
    }
}

impl super::hit::Hittable for Plane {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut super::hit::HitRecord) -> bool {
        let denominator = dot(self.normal, r.direction());
        if denominator.abs() < 1e-6 {
            return false;
        }
        let t = dot(self.point - r.origin(), self.normal) / denominator;
        if t < t_min || t > t_max {
            return false;
        }

        rec.t = t;
        rec.p = r.at(rec.t);
        rec.normal = self.normal;
        rec.mat = Some(self.mat.clone());
        true
    }
}
