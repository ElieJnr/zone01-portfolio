use std::rc::Rc;
use crate::{models::{ray::Ray, vector::*}, renderer::material::Material};

#[derive(Clone, Default)]
pub struct IntersectionRecord {
    pub intersection_point: Point3,
    pub surface_normal: Vec3,
    pub material: Option<Rc<dyn Material>>,
    pub distance: f64,
    pub is_front_face: bool,
}

impl IntersectionRecord {
    pub fn new() -> IntersectionRecord {
        Default::default()
    }

    pub fn set_surface_normal_orientation(&mut self, ray: &Ray, outward_normal: Vec3) {
        // Vérifie si le rayon frappe la face avant en calculant le produit scalaire.
        self.is_front_face = dot(ray.direction(), outward_normal) < 0.0;
        
        self.surface_normal = if self.is_front_face {
            outward_normal
        } else {
            -outward_normal
        };
    }
}

pub trait Object {
    fn hit(&self, ray: &Ray, distance_min: f64, distance_max: f64, record_intersection: &mut IntersectionRecord) -> bool;
}
