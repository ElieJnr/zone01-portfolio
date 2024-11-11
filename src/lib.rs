pub mod models;
pub mod utils;
pub mod renderer;
pub mod scene;


use std::fs::File;
use std::io::{self, Write};

use models::color::{self, Color};
use models::constants;
use models::vector::{Point3, Vec3};
use scene::camera::Camera;
use scene::light::Light;
use scene::objects::hittable_list::HittableList;
use scene::plane_scene::plane_scene;
use scene::scene::random_scene;
use scene::sphere_scene::sphere_scene;
use utils::display::{display_completion_message, display_progress_bar, open_img};
use utils::settings::RenderSettings;





pub fn render_image(cam: &Camera, world: &HittableList, light: Light, output_filename: &str, settings: &RenderSettings) {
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
            let pixel_color = compute_pixel_color(i, j, cam, world, light, settings);
            pixels.push(pixel_color);
        }
    }

    for pixel_color in pixels {
        color::write_color(&mut file, pixel_color, settings.samples_per_pixel);
    }
}

pub fn compute_pixel_color(i: i32, j: i32, cam: &Camera, world: &HittableList, light: Light, settings: &RenderSettings) -> Color {
    let mut pixel_color = Color::new(0.0, 0.0, 0.0);
    for _ in 0..settings.samples_per_pixel {
        let u = (i as f64 + constants::random_double()) / (settings.image_width - 1) as f64;
        let v = (j as f64 + constants::random_double()) / (settings.image_height - 1) as f64;
        let r = cam.get_ray(u, v);
        pixel_color += r.ray_color(world, &light, settings.max_depth);
    }
    pixel_color
}

pub fn setup_scene() -> Vec<HittableList> {
    let mut scenes = Vec::new();
    let world1 = random_scene();
    // let scene1 = sphere_scene();
    // let scene2 = plane_scene();

    // scenes.push(scene2);
    scenes.push(world1);
    // scenes.push(scene1);

    scenes
}

pub fn setup_camera(settings: &RenderSettings) -> Camera {
    let lookfrom = Point3::new(5.0, 2.0, 5.0);

    // Point où la caméra est dirigée.
    let lookat = Point3::new(0.0, 0.0, 0.0);

    // Vecteur "up" de la caméra, qui définit l'orientation verticale.
    let vup = Point3::new(0.0, 1.0, 0.0);

    // Distance focale pour capturer toute la scène.
    let dist_to_focus = 100.0;

    // Ouverture de la caméra pour configurer la mise au point . 
    let aperture = 0.0;

    Camera::new(
        lookfrom,
        lookat,
        vup,
        30.0,
        settings.aspect_ratio,
        aperture,
        dist_to_focus,
    )
}

pub fn setup_light(intensity: f64) -> Light {
    Light {
        position: Vec3::new(4.0, 15.0, 10.0),
        color: Color::new(1.0, 1.0, 1.0),
        intensity,
    }
}

pub fn check_options(){
    println!("                                          ╔═══════════════════════════════╗");
    println!("                                          ║   welcome to our Ray_tracer   ║");
    println!("                                          ╚═══════════════════════════════╝");
    println!("╔═                                                                                                                                                ═╗");
    println!("     (1). a scene with a sphere");
    println!("     (2). a scene with a flat plane and a cube with lower brightness than in the sphere image");
    println!("     (3). a scene with one of each of all the objects (one cube, one sphere, one cylinder and one flat plane)");
    println!("     (4). a scene like the previous one, but with the camera in another position (thus generating the same image from a different perspective)");
    println!("     Please enter the number of your choice:");
    println!("╚═                                                                                                                                                ═╝");

    let mut choice = String::new();
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut choice).unwrap();
    let choice: u32 = choice.trim().parse().unwrap_or(0);

    match choice {
        1 => {
            println!("Creating a scene with a sphere...");
            let scene = sphere_scene();
            render_scene(scene);
        }
        2 => {
            println!("Creating a scene with a flat plane and a cube...");
            let scene = plane_scene();
            render_scene(scene);
        }
        3 => {
            println!("Creating a scene with one of each object...");
            let scene = random_scene();
            render_scene(scene);
        }
        4 => {
            println!("Creating a scene with the camera in another position...");
            let scene = random_scene(); 
            render_scene(scene);
        }
        _ => {
            println!("Hello Motherfucker :)");
        }
    }
}

pub fn render_scene(scene: HittableList) {
        let settings = RenderSettings::new(500, 3.0 / 2.0, 50, 50);
        let cam = setup_camera(&settings);
        let light = setup_light(1.0);
        let output_filename = "output_scene.ppm";
        render_image(&cam, &scene, light, &output_filename, &settings);
        display_completion_message();
        open_img(&output_filename);
}