pub mod models;
pub mod renderer;
pub mod scene;
pub mod utils;

use std::fs::File;
use std::io::{self, Write};

use models::{
    color::{self, Color},
    vector::*,
};
use scene::{
    camera::Camera, light::Light, objects::hittable_list::SceneObjects, scene1::sphere_scene,
    scene2::plane_scene, scene3::scene3, scene5::scene5,
};
use utils::constants::random_double;
use utils::{display::*, settings::RenderSettings};

pub fn render_image(
    cam: &Camera,
    world: &SceneObjects,
    light: Light,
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
            let pixel_color = compute_pixel_color(i, j, cam, world, light, settings);
            pixels.push(pixel_color);
        }
    }

    for pixel_color in pixels {
        color::write_color(&mut file, pixel_color, settings.samples_per_pixel);
    }
}

pub fn compute_pixel_color(
    i: i32,
    j: i32,
    cam: &Camera,
    world: &SceneObjects,
    light: Light,
    settings: &RenderSettings,
) -> Color {
    let mut pixel_color = Color::new(0.0, 0.0, 0.0);
    for _ in 0..settings.samples_per_pixel {
        let u = (i as f64 + random_double()) / (settings.image_width - 1) as f64;
        let v = (j as f64 + random_double()) / (settings.image_height - 1) as f64;
        let r = cam.get_ray(u, v);
        pixel_color += r.ray_color(world, &light, settings.max_depth);
    }
    pixel_color
}

pub fn setup_camera(settings: &RenderSettings) -> Camera {
    let lookfrom = Point3::new(5.0, 2.0, 7.0);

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

fn setup_custom_camera_for_scene4(settings: &RenderSettings) -> Camera {
    let lookfrom = Point3::new(-6.0, 8.0, -10.0);
    let lookat = Point3::new(0.0, 0.0, 0.0);
    let vup = Point3::new(0.0, 1.0, 0.0);
    let dist_to_focus = 100.0;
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

pub fn check_options(settings: &RenderSettings) {
    println!("                                  ╔═══════════════════════════════╗");
    println!("                                  ║   WELCOME TO OUR RAY_TRACER   ║");
    println!("                                  ╚═══════════════════════════════╝");
    println!("╔═                                                                                                      ═╗");
    println!("    (1). a scene with a sphere");
    println!("    (2). a scene with a flat plane and a cube with lower brightness than in the sphere image");
    println!("    (3). a scene with one of each of all the objects (one cube, one sphere, one cylinder and one flat plane)");
    println!("    (4). a scene like the previous one, but with the camera in another position (same image from a different perspective)");
    println!("    (5). a scene with one of each object, including bonus elements (particles, fluids, refractive objects)");
    println!("     Please enter the number of your choice:");
    println!("╚═                                                                                                      ═╝");

    let choice = get_player_choice();
    let mut intensity = 1.0;

    let (scene, cam) = match choice {
        1 => {
            println!("Creating a scene with a sphere...");
            (sphere_scene(), setup_camera(&settings))
        }
        2 => {
            println!("Creating a scene with a flat plane and a cube...");
            intensity = 0.2;
            (plane_scene(), setup_camera(&settings))
        }
        3 => {
            println!("Creating a scene with one of each object...");
            (scene3(), setup_camera(&settings))
        }
        4 => {
            println!("Creating the scene N°3 with the camera in another position...");
            (scene3(), setup_custom_camera_for_scene4(&settings))
        }
        5 => {
            println!("Creating a scene with one of each object...");
            (scene5(), setup_camera(&settings))
        }
        _ => {
            println!("🤡 Hello Motherfucker 🤡");
            return;
        }
    };

    render_scene_with_camera(*settings, scene, &cam, choice, intensity);
}

fn get_player_choice() -> u32 {
    let mut choice = String::new();
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut choice).unwrap();
    choice.trim().parse().unwrap_or(0)
}

pub fn render_scene_with_camera(
    settings: RenderSettings,
    scene: SceneObjects,
    cam: &Camera,
    scene_num: u32,
    intensity: f64,
) {
    let light = setup_light(intensity);
    let output_filename = format!("output_scene{}.ppm", scene_num);
    render_image(cam, &scene, light, &output_filename, &settings);
    display_completion_message();
    open_img(&output_filename);
}
