use rand::Rng;
use sdl2::{
    event::Event,
    keyboard::Keycode,
    rect::{Point, Rect},
    render::Canvas,
    video::Window,
    EventPump,
};

use crate::models::{
    roads::{SCREEN_SIZE, TITLE},
    vehicle::{Direction, Route, Vehicles},
};

pub fn window() -> (Canvas<Window>, EventPump) {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window(TITLE, SCREEN_SIZE, SCREEN_SIZE)
        .position_centered()
        .build()
        .unwrap();

    let canvas = window.into_canvas().build().unwrap();
    let event_pump = sdl_context.event_pump().unwrap();

    (canvas, event_pump)
}

pub fn randomize_position(direction: Direction, rand: bool) -> (Point, Route, f64) {
    let mut rng = rand::thread_rng();
    let i =  rng.gen_range(0..2);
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
            _ => None,
        },
        _ => None,
    }
}

pub fn generate_rect(direction: Direction, position: (Point, Route, f64)) -> Rect {
    let future_self = match position.1 {
        Route::Rigth => Rect::new(position.0.x, position.0.y, 40, 40),
        _ => match direction {
            Direction::North => Rect::new(position.0.x, position.0.y, 40, 80),
            Direction::South => Rect::new(position.0.x, position.0.y - 40, 40, 80),
            Direction::East => Rect::new(position.0.x, position.0.y, 80, 40),
            Direction::West => Rect::new(position.0.x - 40, position.0.y, 80, 40),
        },
    };
    future_self
}
