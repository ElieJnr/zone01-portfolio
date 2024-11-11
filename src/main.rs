use rt::scene;
use rt::scene::cylinder_scene::cylinder_scene;
use rt::scene::light::Light;
use rt::scene::objects::hittable_list::HittableList;
use rt::scene::plane_scene::plane_scene;
use rt::scene::sphere_scene::sphere_scene;
use rt::utils::display::open_img;
use std::fs::File;
use std::io::Write;

use rt::utils::settings::RenderSettings;
use rt::{
    models::{
        color::{self, Color},
        constants,
        vector::*,
    },
    scene::camera::Camera,
    utils::display::{display_completion_message, display_progress_bar},
};

fn main() {
    let settings = RenderSettings::new(1200, 3.0 / 2.0, 50, 50);
    let cam = setup_camera(&settings);
    let light = setup_light(1.0);
    let scenes = setup_scene();

    for (index, scene) in scenes.iter().enumerate() {
        let output_filename = format!("output_scene_{}.ppm", index + 1);
        render_image(&cam, scene, light, &output_filename, &settings);
        display_completion_message();
        open_img(&output_filename);
    }
}

fn render_image(cam: &Camera, world: &HittableList, light: Light, output_filename: &str, settings: &RenderSettings) {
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

fn compute_pixel_color(i: i32, j: i32, cam: &Camera, world: &HittableList, light: Light, settings: &RenderSettings) -> Color {
    let mut pixel_color = Color::new(0.0, 0.0, 0.0);
    for _ in 0..settings.samples_per_pixel {
        let u = (i as f64 + constants::random_double()) / (settings.image_width - 1) as f64;
        let v = (j as f64 + constants::random_double()) / (settings.image_height - 1) as f64;
        let r = cam.get_ray(u, v);
        pixel_color += r.ray_color(world, &light, settings.max_depth);
    }
    pixel_color
}

fn setup_scene() -> Vec<HittableList> {
    let mut scenes = Vec::new();
    // let world1 = random_scene();
    let scene1 = sphere_scene();
    let scene2 = plane_scene();
    let scene3 = cylinder_scene();
    scenes.push(scene3);
    scenes.push(scene1);
    scenes.push(scene2);

    scenes
}

fn setup_camera(settings: &RenderSettings) -> Camera {
    // Position d'où la caméra observe la scène. Dans cet exemple, elle est placée à un point élevé
    // avec une certaine distance de l'origine, pour avoir une vue sur la scène.
    let lookfrom = Point3::new(5.0, 2.0, 5.0);

    // Point où la caméra est dirigée, ici vers l'origine (0, 0, 0), ce qui place le centre de la scène à l'origine.
    let lookat = Point3::new(0.0, 0.0, 0.0);

    // Vecteur "up" de la caméra, qui définit l'orientation verticale. Dans cet exemple, il est fixé
    // sur l'axe Y (vers le haut), ce qui garde la caméra en position verticale.
    let vup = Point3::new(0.0, 1.0, 0.0);

    // Distance focale, qui est ici définie de manière arbitraire (1000.0) pour capturer toute la scène.
    // Cela aide à définir la mise au point de la caméra.
    let dist_to_focus = 1000.0;

    // Ouverture de la caméra. Avec une ouverture à 0.0, la profondeur de champ est infinie, 
    // ce qui donne une image entièrement nette, quel que soit la distance des objets.
    let aperture = 0.0;

    // Création d'une instance de la caméra avec les paramètres définis ci-dessus :
    // - 'lookfrom' pour la position de la caméra,
    // - 'lookat' pour le point vers lequel elle est dirigée,
    // - 'vup' pour l'orientation verticale,
    // - Un champ de vision vertical de 30 degrés,
    // - 'settings.aspect_ratio' pour ajuster l'affichage selon le rapport d'aspect spécifié,
    // - 'aperture' et 'dist_to_focus' pour configurer la mise au point et la profondeur de champ.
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


fn setup_light(intensity: f64) -> Light {
    Light {
        position: Vec3::new(-4.0, 5.0, 0.0),
        color: Color::new(1.0, 1.0, 1.0),
        intensity,
    }
}
