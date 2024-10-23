use sdl2::{pixels::Color, render::Canvas, video::Window};

use crate::models::roads::{Road, SCREEN_SIZE};

// pub fn display(canvas: &mut Canvas<Window>, cars: Vec<Vehicles>) {
//     draw_map(canvas);
//     draw_cars(canvas, cars);
// }

pub fn draw_map(canvas: &mut Canvas<Window>) {
    let road: Road = Road::new(SCREEN_SIZE as i32);
    canvas.set_draw_color(Color::WHITE);
    for line in &road.lines {
        canvas.draw_line(line.0, line.1).unwrap();
    }
    canvas.set_draw_color(Color::BLACK);
    canvas.fill_rect(road.intersection).unwrap();
}

// fn draw_cars(canvas: &mut Canvas<Window>, mut cars: Vec<Vehicles>) {
//     for vehicle in cars.iter_mut() {
//         vehicle.update_position();
//         vehicle.draw(canvas);
//     }
// }
