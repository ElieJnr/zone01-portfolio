use std::rc::Rc;

use crate::{models::{color::Color, vector::Point3}, renderer::material::lambertian::Lambertian};
use super::objects::{hittable_list::SceneObjects, sphere::Sphere};

pub fn sphere_scene() -> SceneObjects {
    let mut world = SceneObjects::new();
    Lambertian::new(Color::new(0.0, 0.0, 1.0));
    let sphere_material = Rc::new(Lambertian::new(Color::new(0.0, 0.0, 1.0)));

    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 0.0, -1.0), 
        0.7,                         
        sphere_material,          
    )));

    world
}
