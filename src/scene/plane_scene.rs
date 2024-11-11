use std::rc::Rc;

use crate::{
    models::{
        color::Color,
        vector::{Point3, Vec3},
    },
    renderer::material::*,
};

use super::objects::{cube::Cube, hittable_list::HittableList, plane::Plane, sphere::Sphere};

pub fn plane_scene() -> HittableList {
    let mut world = HittableList::new();
    let ground_material = Rc::new(Lambertian::new(Color::new(0.4, 0.5, 0.4)));

    world.add(Box::new(Plane::new(
        Point3::new(-3.0, 0.0, -3.0),
        Point3::new(3.0, 0.0, 3.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_material.clone(),
    )));

    let cube_material = Rc::new(Lambertian::new(Color::new(1.7, 1.7, 1.0)));

    // a la place d'un sphere nous ajouterons un cube
    world.add(Box::new(Cube::new(
        Point3::new(0.0, 0.0, -1.5), 
        Point3::new(1.0, 1.0, -0.5),   // max corner of the cube
        cube_material,
    )));

    world
}
