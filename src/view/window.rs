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
const NORMAL_VELOCITY: i32 = 4;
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
            let (hard_collision_detected, _too_close) = vehicle.hard_collision(&all_positions);
            let from_left = vehicle.controle_for_left();
            let priority = vehicle.priority(&all_positions);
            let touch_another_car = vehicle.top_touch(&all_positions);
            let ahead_in = vehicle.ahead_in_intersection(&all_positions);

            if vehicle.in_intersection() {
                vehicle.pass_intersection = true;
            }

            if hard_collision_detected {
                vehicle.velocity = 0;
            } else if collision_detected && touch_another_car {
                vehicle.velocity = REDUCED_VELOCITY;
            } else if collision_detected && !touch_another_car {
                if vehicle.has_turned {
                    vehicle.velocity = 20;
                } else {
                    vehicle.velocity = NORMAL_VELOCITY
                }
            } else {
                match vehicle.route {
                    Route::Left => {
                        if !priority && vehicle.in_intersection() {
                            vehicle.velocity = NORMAL_VELOCITY;
                        } else {
                            vehicle.velocity = if (from_left || collision_detected) && !priority {
                                0
                            } else if vehicle.has_turned {
                                20
                            } else {
                                NORMAL_VELOCITY
                            };
                        }
                    }
                    Route::Ahead => {
                        if ahead_in && !vehicle.in_intersection() {
                            vehicle.velocity = REDUCED_VELOCITY;
                        } else {
                            vehicle.velocity = 20;
                        }
                    }
                    _ => {
                        vehicle.velocity = NORMAL_VELOCITY;
                    }
                }
            }

            if _too_close {
                statistic.close_call += 1;
            }

            if !vehicle.in_intersection() && vehicle.has_left_intersection() {
                vehicle.velocity += 20;
            }

            if vehicle.crash(&all_positions) {
                statistic.collision += 1;
            }

            if !statistic.is_open {
                vehicle.update_position();
            }

            if vehicle.intersect() {
                vehicle.turn();
            }

            vehicle.draw(&mut canvas);
            // canvas.set_draw_color(match (hard_collision_detected, collision_detected) {
            //     (true, _) => Color::RED,
            //     (_, true) => Color::YELLOW,
            //     _ => Color::GREEN,
            // });
            // canvas.draw_rect(vehicle.security_rec).unwrap();
            canvas.set_draw_color(Color::BLACK);

            statistic.max_speed = statistic.max_speed.max(vehicle.velocity as u8);
            statistic.min_speed = if statistic.min_speed == 0 {
                vehicle.velocity as u8
            } else {
                statistic.min_speed.min(vehicle.velocity as u8)
            };

            if vehicle.is_out_of_windows() {
                let elapsed_time = vehicle.entry_time.elapsed();

                statistic.max_time = Some(
                    statistic
                        .max_time
                        .map_or(elapsed_time, |max| max.max(elapsed_time)),
                );
                statistic.min_time = Some(
                    statistic
                        .min_time
                        .map_or(elapsed_time, |min| min.min(elapsed_time)),
                );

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
