use lambertian::Lambertian;

use super::objects::{cylinder::Cylinder, hittable_list::SceneObjects};
use crate::{
    models::{color::Color, vector::Point3},
    renderer::material::*,
};
use std::rc::Rc;

pub fn cylinder_scene() -> SceneObjects {
    let mut world = SceneObjects::new();
    Lambertian::new(Color::new(0.0, 0.0, 1.0));
    let cylinder_material = Rc::new(Lambertian::new(Color::new(0.0, 0.0, 1.0)));

    world.add(Box::new(Cylinder::new(
        Point3::new(0.0, 0.0, -1.0),
        0.5,
        1.0,
        cylinder_material,
    )));

    world
}
