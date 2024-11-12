use std::rc::Rc;

use crate::{models::{color::Color, constants, vector::{Point3, Vec3}}, renderer::material::{lambertian::Lambertian, metal::Metal}};

use super::objects::{cube::Cube, cylinder::Cylinder, hittable_list::HittableList, sphere::Sphere};

// use std::rc::Rc;

pub fn random_scene() -> HittableList {
    let mut world = HittableList::new();

    let ground_material = Rc::new(Lambertian::new(Color::new(1.5, 0.6, 0.9)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    for a in -2..2 {
        for b in -2..2 {
            let choose_mat = constants::random_double();
            let center = Point3::new(
                a as f64 + 0.9 * constants::random_double(),
                0.2,
                b as f64 + 0.9 * constants::random_double(),
            );

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.5 {
                    // Diffuse Sphere
                    let albedo = Color::random() * Color::random();
                    let sphere_material = Rc::new(Lambertian::new(albedo));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else if choose_mat < 0.7 {
                    // Diffuse Cube
                    let albedo = Color::random() * Color::random();
                    let cube_material = Rc::new(Lambertian::new(albedo));
                    let min = center - Vec3::new(0.0, 0.0, 0.0); // Small cube size
                    let max = center + Vec3::new(0.0, 0.0, 0.0);
                    world.add(Box::new(Cube::new(min, max, cube_material)));
                } else if choose_mat < 0.85 {
                    // Metal Sphere
                    let albedo = Color::random_range(0.5, 1.0);
                    let sphere_material = Rc::new(Metal::new(albedo));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else {
                    // Metal Cube
                    let albedo = Color::random_range(0.5, 1.0);
                    let cube_material = Rc::new(Metal::new(albedo));
                    let min = center - Vec3::new(0.0, 0.0, 0.0); // Small cube size
                    let max = center + Vec3::new(0.0, 0.0, 0.0);
                    world.add(Box::new(Cube::new(min, max, cube_material)));
                }
            }
        }
    }

    // Larger, unique objects
    let material1 = Rc::new(Lambertian::new(Color::new(0.4, 0.2, 0.1)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 1.0, -3.0),
        1.0,
        material1,
    )));

    let material2 = Rc::new(Lambertian::new(Color::new(0.4, 0.2, 0.1)));
    world.add(Box::new(Cube::new(
        Point3::new(-4.5, 0.0, 0.0),
        Point3::new(-3.5, 1.0, 1.0),
        material2,
    )));

    let material3 = Rc::new(Lambertian::new(Color::new(0.4, 0.2, 0.1)));
    world.add(Box::new(Cylinder::new(
        Point3::new(3.5, 0.0, -3.0),
        0.5,
        1.0,
        material3
    )));

    world
}
