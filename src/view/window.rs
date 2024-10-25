extern crate sdl2;
use sdl2::{
    event::Event,
    keyboard::Keycode,
    pixels::Color,
    rect::{Point, Rect},
};
use uuid::Uuid;

use crate::{
    models::vehicle::{Direction, Vehicles},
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

        let all_positions: Vec<(Uuid, Rect, Direction, Point, i32)> = vehicles
            .iter()
            .map(|v| {
                (
                    v.id,
                    v.security_rec,
                    v.direction,
                    Point::new(v.rect.x, v.rect.y),
                    v.velocity,
                )
            })
            .collect();

        vehicles.retain(|&x| !x.is_out_of_windows());

        for vehicle in vehicles.iter_mut() {
            let mut should_stop = false;
            let front_rect = get_front_face_rect(&vehicle.security_rec, &vehicle.direction);
            let mut min_distance = f64::MAX;

            let slow_down_distance = 100.0;

            for (other_id, other_rect, other_direction, other_pos, other_velocity) in &all_positions
            {
                if vehicle.id != *other_id {
                    if front_rect.has_intersection(*other_rect) {
                        let same_lane = is_same_lane(
                            &vehicle.direction,
                            &Point::new(vehicle.rect.x, vehicle.rect.y),
                            other_direction,
                            other_pos,
                        );

                        if same_lane {
                            if is_vehicle_ahead(
                                &vehicle.direction,
                                &Point::new(vehicle.rect.x, vehicle.rect.y),
                                other_pos,
                            ) {
                                should_stop = true;

                                if *other_velocity > 0 {
                                    vehicle.velocity = *other_velocity;
                                    should_stop = false;
                                }
                            }
                        } else {
                            if !has_priority_over(&vehicle.direction, other_direction) {
                                should_stop = true;
                            }
                        }
                    }

                    let distance =
                        calculate_distance(&Point::new(vehicle.rect.x, vehicle.rect.y), other_pos);

                    if distance < min_distance {
                        min_distance = distance;
                    }
                }
            }

            if !should_stop {
                if min_distance < slow_down_distance {
                    let speed_factor = (min_distance / slow_down_distance).min(1.0);
                    vehicle.velocity = (2.0 * speed_factor).round() as i32;
                    if vehicle.velocity < 1 {
                        vehicle.velocity = 1;
                    }
                } else {
                    if vehicle.velocity < 2 {
                        vehicle.velocity += 1;
                    }
                }
                vehicle.update_position();
            } else {
                vehicle.velocity = 0;
            }

            if vehicle.intersect() {
                vehicle.turn();
            }

            // Dessiner
            vehicle.draw(&mut canvas);
            canvas.set_draw_color(Color::GREEN);
            canvas.draw_rect(vehicle.security_rec).unwrap();
            canvas.set_draw_color(Color::RED);
            canvas.draw_rect(front_rect).unwrap();
            canvas.set_draw_color(Color::BLACK);
        }

        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}

fn calculate_distance(pos1: &Point, pos2: &Point) -> f64 {
    let dx = (pos1.x - pos2.x) as f64;
    let dy = (pos1.y - pos2.y) as f64;
    (dx * dx + dy * dy).sqrt()
}

fn get_front_face_rect(security_rec: &Rect, direction: &Direction) -> Rect {
    let thickness = 5;
    match direction {
        Direction::North => Rect::new(
            security_rec.x,
            security_rec.bottom() - thickness,
            security_rec.width(),
            thickness as u32,
        ),
        Direction::South => Rect::new(
            security_rec.x,
            security_rec.y,
            security_rec.width(),
            thickness as u32,
        ),
        Direction::East => Rect::new(
            security_rec.right() - thickness,
            security_rec.y,
            thickness as u32,
            security_rec.height(),
        ),
        Direction::West => Rect::new(
            security_rec.x,
            security_rec.y,
            thickness as u32,
            security_rec.height(),
        ),
    }
}

fn is_same_lane(dir1: &Direction, pos1: &Point, dir2: &Direction, pos2: &Point) -> bool {
    match (dir1, dir2) {
        (Direction::North, Direction::North) | (Direction::South, Direction::South) => {
            (pos1.x - pos2.x).abs() < 20
        }
        (Direction::East, Direction::East) | (Direction::West, Direction::West) => {
            (pos1.y - pos2.y).abs() < 20
        }
        _ => false,
    }
}

fn is_vehicle_ahead(dir: &Direction, pos1: &Point, pos2: &Point) -> bool {
    match dir {
        Direction::North => pos2.y < pos1.y,
        Direction::South => pos2.y > pos1.y,
        Direction::East => pos2.x > pos1.x,
        Direction::West => pos2.x < pos1.x,
    }
}

fn has_priority_over(direction: &Direction, other_direction: &Direction) -> bool {
    match (direction, other_direction) {
        (Direction::North, Direction::West) => true,
        (Direction::East, Direction::North) => true,
        (Direction::South, Direction::East) => true,
        (Direction::West, Direction::South) => true,
        _ => false,
    }
}
