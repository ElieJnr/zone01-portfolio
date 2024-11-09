use rayon::prelude::*;
use std::io::Write;
use std::{fs::File, rc::Rc};

use rt::renderer::material::Dielectric;
use rt::scene::objects::hittable_list::HittableList;
use rt::scene::plane_scene::plane_scene;
use rt::scene::sphere_scene::sphere_scene;
use rt::utils::display::open_img;

use rt::utils::settings::RenderSettings;
use rt::{
    models::{
        color::{self, Color},
        constants,
        ray::*,
        vector::*,
    },
    renderer::material::{Lambertian, Metal},
    scene::{camera::Camera, objects::sphere::Sphere},
    utils::display::{display_completion_message, display_progress_bar},
};

fn main() {
    let settings = RenderSettings::new(1200, 3.0 / 2.0, 10, 25);
    let cam = setup_camera(&settings);
    let world = setup_scene();

    render_image(&cam, &world, "output.ppm", &settings);
    display_completion_message();
    open_img("output.ppm");
}

fn render_image(
    cam: &Camera,
    world: &HittableList,
    output_filename: &str,
    settings: &RenderSettings,
) {
    let mut file = File::create(output_filename).unwrap();

    writeln!(
        file,
        "P3\n{} {}\n255",
        settings.image_width, settings.image_height
    )
    .unwrap();

    let mut pixels: Vec<Color> =
        Vec::with_capacity((settings.image_width * settings.image_height) as usize);

    for j in (0..settings.image_height).rev() {
        display_progress_bar(settings.image_height - j, settings.image_height);
        for i in 0..settings.image_width {
            let pixel_color = compute_pixel_color(i, j, cam, world, settings);
            pixels.push(pixel_color);
        }
    }

    for pixel_color in pixels {
        color::write_color(&mut file, pixel_color, settings.samples_per_pixel);
    }
}

fn compute_pixel_color(
    i: i32,
    j: i32,
    cam: &Camera,
    world: &HittableList,
    settings: &RenderSettings,
) -> Color {
    let mut pixel_color = Color::new(0.0, 0.0, 0.0);
    for _ in 0..settings.samples_per_pixel {
        let u = (i as f64 + constants::random_double()) / (settings.image_width - 1) as f64;
        let v = (j as f64 + constants::random_double()) / (settings.image_height - 1) as f64;
        let r = cam.get_ray(u, v);
        pixel_color += ray_color(&r, world, settings.max_depth);
    }
    pixel_color
}

fn setup_scene() -> HittableList {
    // let mut world = random_scene();
    // let mut world = sphere_scene();
    let mut world = plane_scene();

    // let material_ground = Rc::new(Lambertian::new(Color::new(0.1, 0.1, 0.1)));
    // let material_center = Rc::new(Lambertian::new(Color::new(0.1, 0.2, 0.5)));
    // let material_left = Rc::new(Dielectric::new(1.5));
    // let material_right = Rc::new(Metal::new(Color::new(0.8, 0.6, 0.2)));

    // world.add(Box::new(Sphere::new(
    //     Point3::new(0.0, -100.5, -1.0),
    //     100.0,
    //     material_ground,
    // )));

    // world.add(Box::new(Sphere::new(
    //     Point3::new(0.0, 0.0, -1.0),
    //     0.5,
    //     material_center,
    // )));
    // world.add(Box::new(Sphere::new(
    //     Point3::new(-1.0, 0.0, -1.0),
    //     0.5,
    //     material_left.clone(),
    // )));
    // world.add(Box::new(Sphere::new(
    //     Point3::new(-1.0, 0.0, -1.0),
    //     -0.45,
    //     material_left,
    // )));
    // world.add(Box::new(Sphere::new(
    //     Point3::new(1.0, 0.0, -1.0),
    //     0.5,
    //     material_right,
    // )));

    world
}

fn setup_camera(settings: &RenderSettings) -> Camera {
    let lookfrom = Point3::new(13.0, 2.0, 3.0);
    let lookat = Point3::new(0.0, 0.0, 0.0);
    let vup = Point3::new(0.0, 1.0, 0.0);
    let dist_to_focus = 10.0;
    let aperture = 0.1;

    Camera::new(
        lookfrom,
        lookat,
        vup,
        20.0,
        settings.aspect_ratio,
        aperture,
        dist_to_focus,
    )
}
