use std::time::Duration;

use rand::Rng;
use sdl2::{
    event::Event,
    keyboard::Keycode,
    rect::{Point, Rect},
    render::{Canvas, WindowCanvas},
    ttf::{Font, Sdl2TtfContext},
    video::Window,
    EventPump,
};

use crate::models::{
    roads::{SCREEN_SIZE, TITLE},
    stats::Stats,
    vehicle::{Direction, Route, Vehicles},
};

pub fn window() -> (Canvas<Window>, EventPump, Sdl2TtfContext) {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    let ttf_context = sdl2::ttf::init().unwrap();

    let window = video_subsystem
        .window(TITLE, SCREEN_SIZE, SCREEN_SIZE)
        .position_centered()
        .build()
        .unwrap();

    let canvas = window.into_canvas().build().unwrap();
    let event_pump = sdl_context.event_pump().unwrap();

    (canvas, event_pump, ttf_context)
}

pub fn randomize_position(direction: Direction, rand: bool) -> (Point, Route, f64) {
    let mut rng = rand::thread_rng();
    let i = rng.gen_range(0..3);
    let mut new_direction = direction;
    if rand {
        let all_direction: [Direction; 4] = [
            Direction::East,
            Direction::North,
            Direction::South,
            Direction::West,
        ];
        let j = rng.gen_range(0..4);
        new_direction = all_direction[j];
    }
    match new_direction {
        Direction::East => {
            let all_position = [
                (Point::new(0, 455), Route::Left, 180.),
                (Point::new(0, 505), Route::Ahead, 180.),
                (Point::new(0, 555), Route::Rigth, 180.),
            ];
            all_position[i]
        }
        Direction::North => {
            let all_position = [
                (Point::new(405, 0), Route::Left, 270.),
                (Point::new(305, 0), Route::Rigth, 270.),
                (Point::new(355, 0), Route::Ahead, 270.),
            ];
            all_position[i]
        }
        Direction::South => {
            let all_position = [
                (Point::new(455, 850), Route::Left, 90.),
                (Point::new(505, 850), Route::Ahead, 90.),
                (Point::new(555, 850), Route::Rigth, 90.),
            ];
            all_position[i]
        }
        Direction::West => {
            let all_position = [
                (Point::new(850, 405), Route::Left, 0.),
                (Point::new(850, 305), Route::Rigth, 0.),
                (Point::new(850, 355), Route::Ahead, 0.),
            ];
            all_position[i]
        }
    }
}

pub fn match_key(event: Event) -> Option<Vehicles> {
    match event {
        Event::KeyDown {
            keycode: Some(key), ..
        } => match key {
            Keycode::Up => Some(Vehicles::new(Direction::South, false)),
            Keycode::Down => Some(Vehicles::new(Direction::North, false)),
            Keycode::Left => Some(Vehicles::new(Direction::West, false)),
            Keycode::Right => Some(Vehicles::new(Direction::East, false)),
            Keycode::R => {
                let all_direction = [
                    Direction::East,
                    Direction::North,
                    Direction::South,
                    Direction::West,
                ];
                let mut rng = rand::thread_rng();
                let i = rng.gen_range(0..=3);
                Some(Vehicles::new(all_direction[i], false))
            }
            _ => None,
        },
        _ => None,
    }
}

pub fn generate_rect(direction: Direction, position: (Point, Route, f64)) -> Rect {
    let future_self = match position.1 {
        Route::Rigth => Rect::new(position.0.x, position.0.y, 40, 40),
        _ => match direction {
            Direction::North => Rect::new(position.0.x, position.0.y, 45, 100),
            Direction::South => Rect::new(position.0.x, position.0.y - 60, 40, 100),
            Direction::East => Rect::new(position.0.x, position.0.y, 100, 45),
            Direction::West => Rect::new(position.0.x - 60, position.0.y, 100, 40),
        },
    };
    future_self
}

pub fn stats_layout(canvas: &mut WindowCanvas, stats: Stats, font: &Font) {
    canvas.clear();
    let mut surface = font
        .render("STATS")
        .blended(sdl2::pixels::Color::WHITE)
        .unwrap();
    let mut size = surface.size();
    let texture_creator = canvas.texture_creator();
    let mut texture = texture_creator
        .create_texture_from_surface(&surface)
        .unwrap();
    let mut rect = Rect::new(300, 260, size.0, size.1);
    canvas.copy(&texture, None, rect).unwrap();
    for i in 0..8 {
        let mut text = format!("Collision  {} ", stats.collision);
        match i {
            0 => text = format!("total cars: {}", stats.car_count),
            1 => text = format!("Cars passed Intersection: {}", stats.car_passed),
            2 => text = format!("max velocity: {} px/s", stats.max_speed),
            3 => text = format!("min velocity: {} px/s", stats.min_speed),
            4 => {
                text = format!(
                    "max time: {:.2}s ",
                    stats.max_time.unwrap_or(Duration::new(0, 0)).as_secs_f64()
                )
            }
            5 => {
                text = format!(
                    "min time: {:.2}s ",
                    stats.min_time.unwrap_or(Duration::new(0, 0)).as_secs_f64()
                )
            }
            6 => text = format!("Close Call: {} ", stats.close_call),
            _ => {}
        }
        surface = font
            .render(&text)
            .blended(sdl2::pixels::Color::WHITE)
            .unwrap();
        size = surface.size();
        rect = Rect::new(300, 320 + 40 * i, size.0, size.1);
        texture = texture_creator
            .create_texture_from_surface(&surface)
            .unwrap();
        canvas.copy(&texture, None, rect).unwrap();
    }
}

pub fn generate_top(direction: Direction, position: (Point, Route, f64)) -> Rect {
    match position.1 {
        Route::Rigth => Rect::new(position.0.x, position.0.y, 0, 0),
        _ => match direction {
            Direction::North => Rect::new(position.0.x, position.0.y + 99, 45, 1),
            Direction::South => Rect::new(position.0.x, position.0.y - 60, 40, 1),
            Direction::East => Rect::new(position.0.x + 99, position.0.y, 1, 45),
            Direction::West => Rect::new(position.0.x - 60, position.0.y, 1, 40),
        },
    }
}

