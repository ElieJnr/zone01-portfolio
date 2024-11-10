use std::rc::Rc;
use crate::{models::{color::Color, vector::Point3}, renderer::material::*};
use super::objects::{hittable_list::HittableList, sphere::Sphere};

pub fn sphere_scene() -> HittableList {
    let mut world = HittableList::new();
    Lambertian::new(Color::new(0.0, 0.0, 1.0));
    // let sphere_material = Rc::new(Metal::new(Color::new(0.8, 0.6, 0.2)));
    let sphere_material = Rc::new(Lambertian::new(Color::new(0.0, 0.0, 1.0)));

    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 0.0, -1.0), 
        0.5,                         
        sphere_material,          
    )));

    world
}
