extern crate sdl2;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::render::Canvas;
use sdl2::video::Window;
use sdl2::EventPump;
use std::time::Duration;

use crate::models::roads::Road;
use crate::models::vehicle::{Direction, Vehicles};

const SCREEN_SIZE: u32 = 900;

const TITLE: &str = "SMART ROAD";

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
pub fn event_loop() {
    let (mut canvas, mut event_pump) = window();
    let mut vehicles: Vec<Vehicles> = Vec::new(); // Store all vehicles in this vector

    let map = Road::new(SCREEN_SIZE as i32);

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::R),
                    ..
                } => println!("r"),
                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    ..
                } => {
                    let v = Vehicles::new(Direction::South, false);
                    vehicles.push(v); // Add new vehicle
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => {
                    let v = Vehicles::new(Direction::North, false);
                    vehicles.push(v);
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    let v = Vehicles::new(Direction::West, false);
                    vehicles.push(v);
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => {
                    let v = Vehicles::new(Direction::East, false);
                    vehicles.push(v);
                }
                _ => {}
            }
        }

        canvas.clear();
        map.draw(&mut canvas).unwrap();

        for vehicle in vehicles.iter_mut() {
            vehicle.update_position(); 
            vehicle.draw(&mut canvas); 
        }

        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60)); 
    }
}
