extern crate sdl2;
use sdl2::{event::Event, keyboard::Keycode};

use crate::{
    models::vehicle::Vehicles,
    utils::utils_f::{match_key, window},
};
use std::time::Duration;

use super::interface::draw_map;

pub fn event_loop() {
    let (mut canvas, mut event_pump) = window();
    let mut vehicles: Vec<Vehicles> = Vec::new();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown { .. } => {
                    let vehicle = match_key(event);
                    if !vehicle.is_none() {
                        vehicles.push(vehicle.unwrap());
                    }
                }
                _ => {}
            }
        }

        canvas.clear();

        draw_map(&mut canvas);

        for vehicle in vehicles.iter_mut() {
            vehicle.update_position();
            if vehicle.intersect() {
                println!("intersect");
                vehicle.turn();
            }
            vehicle.draw(&mut canvas);
        }

        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}
