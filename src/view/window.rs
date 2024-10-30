extern crate sdl2;
use sdl2::{event::Event, keyboard::Keycode, pixels::Color, rect::Rect};
use uuid::Uuid;

use crate::{
    models::{
        stats::Stats,
        vehicle::{Direction, Route, Vehicles},
    },
    utils::utils_f::{match_key, stats_layout, window},
};
use std::time::Duration;

use super::interface::draw_map;

const MIN_SPAWN_DISTANCE: f32 = 400.0;
const NORMAL_VELOCITY: i32 = 6;
const REDUCED_VELOCITY: i32 = 1;

pub fn event_loop() {
    let (mut canvas, mut event_pump, ttf_context) = window();
    let mut vehicles: Vec<Vehicles> = Vec::new();
    let mut statistic = Stats::new();
    let font = ttf_context
        .load_font("src/assets/Roboto-Black.ttf", 32)
        .unwrap();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    if statistic.is_open {
                        break 'running;
                    } else {
                        statistic.is_open = true;
                    }
                }
                Event::KeyDown { .. } => {
                    let vehicle = match_key(event);
                    if let Some(new_vehicle) = vehicle {
                        let mut can_spawn = true;
                        for vehicle in &vehicles {
                            if vehicle.distance_to(&new_vehicle) < MIN_SPAWN_DISTANCE
                                && vehicle.route == new_vehicle.route
                            {
                                can_spawn = false;
                                break;
                            }
                        }

                        if can_spawn {
                            vehicles.push(new_vehicle);
                            statistic.car_count += 1;
                        } else {
                            // println!("too close... ");
                        }
                    }
                }
                _ => {}
            }
        }

        canvas.clear();
        draw_map(&mut canvas);

        let all_positions: Vec<(Uuid, Rect, Rect, Direction, Route)> = vehicles
            .iter()
            .map(|v| (v.id, v.security_rec, v.rect, v.direction, v.route))
            .collect();

        vehicles.retain(|&x| !x.is_out_of_windows());

        for vehicle in vehicles.iter_mut() {
            let collision_detected = vehicle.detect_collision(&all_positions);
            let (hard_collision_detected, too_close) = vehicle.hard_collision(&all_positions);
            let from_left = vehicle.controle_for_left();
            let priority = vehicle.priority(&all_positions);

            // if too_close && vehicle.in_intersection() {
            //     statistic.close_call += 1;
            // }
            if hard_collision_detected {
                vehicle.velocity = 0;
            } else if collision_detected {
                vehicle.velocity = REDUCED_VELOCITY;
            } else if vehicle.route == Route::Left {
                if !priority && vehicle.in_intersection() {
                    if vehicle.route == Route::Ahead {
                        vehicle.velocity = 20;
                    } else {
                        vehicle.velocity = NORMAL_VELOCITY;
                    }
                } else {
                    if (from_left || collision_detected) && !priority {
                        vehicle.velocity = 0;
                    } else {
                        if vehicle.route == Route::Ahead {
                            vehicle.velocity = 20;
                        } else {
                            vehicle.velocity = NORMAL_VELOCITY;
                        }
                    }
                }
            } else {
                if vehicle.route == Route::Ahead {
                    vehicle.velocity = 20;
                } else {
                    vehicle.velocity = NORMAL_VELOCITY;
                }
            }

            if vehicle.crash(&all_positions) {
                statistic.collision += 1;
            }

            vehicle.update_position();

            if vehicle.intersect() {
                vehicle.turn();
            }

            vehicle.draw(&mut canvas);
            canvas.set_draw_color(match (hard_collision_detected, collision_detected) {
                (true, _) => Color::RED,
                (_, true) => Color::YELLOW,
                _ => Color::GREEN,
            });
            canvas.draw_rect(vehicle.security_rec).unwrap();
            canvas.set_draw_color(Color::BLACK);

            statistic.max_speed = statistic.max_speed.max(vehicle.velocity as u8);
            statistic.min_speed = if statistic.min_speed == 0 {
                vehicle.velocity as u8
            } else {
                statistic.min_speed.min(vehicle.velocity as u8)
            };

            if vehicle.is_out_of_windows() {
                let elapsed_time = vehicle.entry_time.elapsed();

                if let Some(max) = statistic.max_time {
                    if elapsed_time > max {
                        statistic.max_time = Some(elapsed_time);
                    }
                } else {
                    statistic.max_time = Some(elapsed_time);
                }

                if let Some(min) = statistic.min_time {
                    if elapsed_time < min {
                        statistic.min_time = Some(elapsed_time);
                    }
                } else {
                    statistic.min_time = Some(elapsed_time);
                }

                statistic.car_passed += 1;
            }
        }

        if statistic.is_open {
            stats_layout(&mut canvas, statistic, &font);
        }

        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}
