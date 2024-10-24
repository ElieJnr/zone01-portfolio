extern crate sdl2;
use sdl2::{event::Event, keyboard::Keycode, rect::Rect};
use uuid::Uuid;

use crate::{
    models::vehicle::Vehicles,
    utils::utils_f::{match_key, window},
};
use std::time::Duration;

use super::interface::draw_map;

const MIN_SPAWN_DISTANCE: f32 = 50.0;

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
                        } else {
                            println!("too close... ");
                        }
                    }
                }
                _ => {}
            }
        }

        canvas.clear();

        draw_map(&mut canvas);

        println!("before retain{}", vehicles.clone().len());

        let mut all_position: Vec<(Rect, Uuid)> = vec![];
        println!("after retain{}", vehicles.clone().len());
        vehicles.retain(|&x| !x.is_out_of_windows());
        for vehicle in vehicles.iter_mut() {
            vehicle.update_position();

            if vehicle.intersect() {
                vehicle.turn();
            }
            all_position.push((vehicle.rect, vehicle.id));

            vehicle.collision(all_position.clone());

            vehicle.draw(&mut canvas);
        }

        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}

// let mut all_positions: HashMap<uuid::Uuid, (Rect, Direction)> = HashMap::new();
// if let Some(position) = all_positions.get_mut(&vehicle.id) {
//     *position = (vehicle.rect, vehicle.direction);
// } else {
//     all_positions.insert(vehicle.id, (vehicle.rect, vehicle.direction));
// }
// if vehicle.gonna_crash(all_positions.clone()) {
//     vehicle.velocity = 0;
// } else {
//     vehicle.velocity = 2;
// }
// println!("{:#?}", all_positions);
