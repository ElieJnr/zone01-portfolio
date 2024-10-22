pub mod models;
pub mod view;

pub use models::Road;
pub use rand::Rng;
pub use sdl2::{pixels::Color, render::Canvas, video::Window, EventPump};

const TITLE: &str = "ROAD INTERSECTION";
const WIDTH: u32 = 720;
const HEIGHT: u32 = 720;

fn random_color() -> Color {
    let mut rng = rand::thread_rng();
    match rng.gen_range(0..3) {
        0 => Color::CYAN,
        1 => Color::YELLOW,
        _ => Color::GREEN,
    }
}
