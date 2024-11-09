use std::io::Write;
use std::{fs::File, rc::Rc};

use rt::renderer::material::Dielectric;
use rt::scene::scene::random_scene;
use rt::utils::display::open_img;
use rt::{
    models::{
        color::{self, Color},
        constants,
        ray::*,
        vector::*,
    },
    renderer::material::{Lambertian, Metal},
    scene::{
        camera::Camera,
        objects::{hittable_list::HittableList, sphere::Sphere},
    },
    utils::display::{display_completion_message, display_progress_bar},
};

fn main() {
     // Image
 
     const ASPECT_RATIO: f64 = 3.0 / 2.0;
     const IMAGE_WIDTH: i32 = 1200;
     const IMAGE_HEIGHT: i32 = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as i32;
     const SAMPLES_PER_PIXEL: i32 = 500;
     const MAX_DEPTH: i32 = 50;


     // World
 
     let mut world = random_scene();
    
    // Camera

    let lookfrom = Point3::new(13.0, 2.0, 3.0);
    let lookat = Point3::new(0.0, 0.0, 0.0);
    let vup = Point3::new(0.0, 1.0, 0.0);
    let dist_to_focus = 10.0;
    let aperture = 0.1;
 
    let cam = Camera::new(
        lookfrom,
        lookat,
        vup,
        20.0,
        ASPECT_RATIO,
        aperture,
        dist_to_focus,
    );
    // World

    // let mut world = HittableList::new();

   
    let material_ground = Rc::new(Lambertian::new(Color::new(0.8, 0.8, 0.0)));
    let material_center = Rc::new(Lambertian::new(Color::new(0.1, 0.2, 0.5)));
    let material_left = Rc::new(Dielectric::new(1.5));
    let material_right = Rc::new(Metal::new(Color::new(0.8, 0.6, 0.2)));

    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.5, -1.0),
        100.0,
        material_ground,
    )));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 0.0, -1.0),
        0.5,
        material_center,
    )));
    world.add(Box::new(Sphere::new(
        Point3::new(-1.0, 0.0, -1.0),
        0.5,
        material_left.clone(),
    )));
    world.add(Box::new(Sphere::new(
        Point3::new(-1.0, 0.0, -1.0),
        -0.45,
        material_left,
    )));
    world.add(Box::new(Sphere::new(
        Point3::new(1.0, 0.0, -1.0),
        0.5,
        material_right,
    )));

    // Render

    let output_filename = "output.ppm";
    let mut file = File::create(output_filename).expect("Impossible de créer le fichier .ppm");

    writeln!(file, "P3\n{} {}\n255", IMAGE_WIDTH, IMAGE_HEIGHT).unwrap();

    for j in (0..IMAGE_HEIGHT).rev() {
        display_progress_bar(IMAGE_HEIGHT - j, IMAGE_HEIGHT);

        for i in 0..IMAGE_WIDTH {
            let mut pixel_color = Color::new(0.0, 0.0, 0.0);
            for _ in 0..SAMPLES_PER_PIXEL {
                let u = (i as f64 + constants::random_double()) / (IMAGE_WIDTH - 1) as f64;
                let v = (j as f64 + constants::random_double()) / (IMAGE_HEIGHT - 1) as f64;
                let r = cam.get_ray(u, v);
                pixel_color += ray_color(&r, &world, MAX_DEPTH);
            }
            color::write_color(&mut file, pixel_color, SAMPLES_PER_PIXEL);
        }
    }

    display_completion_message();
    open_img(output_filename);
}
