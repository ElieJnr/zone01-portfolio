use lambertian::Lambertian;

use super::objects::{cylinder::Cylinder, hittable_list::HittableList};
use crate::{
    models::{color::Color, vector::Point3},
    renderer::material::*,
};
use std::rc::Rc;

pub fn cylinder_scene() -> HittableList {
    let mut world = HittableList::new();
    Lambertian::new(Color::new(0.0, 0.0, 1.0));
    // let sphere_material = Rc::new(Metal::new(Color::new(0.8, 0.6, 0.2)));
    let cylinder_material = Rc::new(Lambertian::new(Color::new(0.0, 0.0, 1.0)));

    world.add(Box::new(Cylinder::new(
        Point3::new(0.0, 0.0, -1.0),
        0.5,
        1.0,
        cylinder_material,
    )));

    world
}
