use std::rc::Rc;

use crate::{models::{color::Color, vector::{Point3, Vec3}}, renderer::material::{Lambertian, Metal, Uniform}};

use super::objects::{hittable_list::HittableList, plane::Plane, sphere::Sphere};

pub fn plane_scene() -> HittableList {
    let mut world = HittableList::new();

    let ground_material = Rc::new(Lambertian::new(Color::new(0.0, 0.0, 1.0)));


    world.add(Box::new(Plane::new(
        Point3::new(0.0, -2.0, 0.0), 
        Vec3::new(0.0, 1.0, 0.0), 
        ground_material,             
    )));

    let cube_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));

    // faudra mettre un cube apres guys
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 0.0, 0.0),
        0.5,                        
        cube_material,              
    )));

    world
}
