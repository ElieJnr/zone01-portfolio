extern crate sdl2;
use sdl2::{event::Event, keyboard::Keycode, pixels::Color, rect::Rect};
use uuid::Uuid;

use crate::{
    models::vehicle::Vehicles,
    utils::utils_f::{match_key, window},
};
use std::time::Duration;

use super::interface::draw_map;

const MIN_SPAWN_DISTANCE: f32 = 100.0;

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
                    if let Some(new_vehicle) = vehicle {
                        let mut can_spawn = true;
                        for vehicle in &vehicles {
                            if vehicle.distance_to(&new_vehicle) < MIN_SPAWN_DISTANCE {
                                can_spawn = false;
                                break;
                            }
                        }

                        if can_spawn {
                            vehicles.push(new_vehicle);
                        }
                    }
                }
                _ => {}
            }
        }

        canvas.clear();

        draw_map(&mut canvas);

        let mut all_position: Vec<(Uuid, Rect)> = vec![];

        vehicles.retain(|&x| !x.is_out_of_windows());

        for vehicle in vehicles.iter_mut() {
            if vehicle.collision(all_position.clone()) {
                vehicle.canmove = false;
            } else {
                vehicle.canmove = true
            }
            if vehicle.canmove {
                vehicle.update_position();
            }

            if vehicle.intersect() {
                vehicle.turn();
            }
            all_position.push((vehicle.id, vehicle.security_rec));

            vehicle.draw(&mut canvas);
            canvas.set_draw_color(Color::GREEN);
            canvas.draw_rect(vehicle.security_rec).unwrap();
            canvas.set_draw_color(Color::BLACK);
        }

        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}
