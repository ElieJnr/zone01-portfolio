use sdl2::{pixels::Color, render::Canvas, video::Window};

use crate::models::roads::{Road, SCREEN_SIZE};

pub fn draw_map(canvas: &mut Canvas<Window>) {
    let road: Road = Road::new(SCREEN_SIZE as i32);
    canvas.set_draw_color(Color::WHITE);
    for line in &road.lines {
        canvas.draw_line(line.0, line.1).unwrap();
    }
    canvas.set_draw_color(Color::BLACK);
    canvas.fill_rect(road.intersection).unwrap();
    // draw_intersect_point(canvas);
}
// pub fn draw_intersect_point(canvas: &mut Canvas<Window>) {
//     // let color = sdl2::pixels::Color::RGB(255, 0, 0);
//     canvas.set_draw_color(Color::GREY);

//     let intersect_points = [
//         sdl2::rect::Rect::new(350, 350, 50, 50),
//         sdl2::rect::Rect::new(500, 350, 50, 50),
//         sdl2::rect::Rect::new(500, 400, 50, 50),
//         sdl2::rect::Rect::new(350, 500, 50, 50),
//         sdl2::rect::Rect::new(500, 500, 50, 50),
//         sdl2::rect::Rect::new(400, 500, 50, 50),
//         sdl2::rect::Rect::new(450, 500, 50, 50),
//         // sdl2::rect::Rect::new(450, 400, 10, 10),
//         // sdl2::rect::Rect::new(450, 450, 10, 10),
//     ];

//     for point in intersect_points.iter() {
//         canvas.fill_rect(*point).unwrap();
//     }
//     canvas.set_draw_color(Color::BLACK);
// }
