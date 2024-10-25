use sdl2::image::LoadTexture;
use sdl2::rect::{Point, Rect};
use sdl2::render::Canvas;
use sdl2::video::Window;
use uuid::Uuid;

use crate::utils::utils_f::{generate_rect, randomize_position};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Debug, Clone, Copy)]
pub enum Route {
    Rigth,
    Ahead,
    Left,
}

#[derive(Debug, Clone, Copy)]

pub struct Vehicles {
    pub id: Uuid,
    pub security_rec: Rect,
    pub canmove: bool,
    pub starting_point: Point,
    pub rect: Rect,
    pub direction: Direction,
    pub route: Route,
    pub angle: f64,
    pub velocity: i32,
}

impl Vehicles {
    pub fn new(direction: Direction, rand: bool) -> Self {
        let position = randomize_position(direction, rand);
        Vehicles {
            id: Uuid::new_v4(),
            security_rec: generate_rect(direction, position),
            canmove: true,
            starting_point: position.0,
            rect: Rect::new(position.0.x, position.0.y, 40, 40),
            direction,
            route: position.1,
            angle: position.2,
            velocity: 2,
        }
    }

    pub fn update_position(&mut self) {
        match self.direction {
            Direction::East => {
                if self.rect.x < 900 {
                    self.security_rec.x += self.velocity;
                    self.rect.x += self.velocity;
                }
            }
            Direction::North => {
                if self.rect.y < 900 {
                    self.security_rec.y += self.velocity;
                    self.rect.y += self.velocity;
                }
            }
            Direction::South => {
                if self.rect.y > -40 {
                    self.security_rec.y -= self.velocity;

                    self.rect.y -= self.velocity;
                }
            }
            Direction::West => {
                if self.rect.x > -40 {
                    self.security_rec.x -= self.velocity;

                    self.rect.x -= self.velocity;
                }
            }
        }
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>) {
        let texture_creator = canvas.texture_creator();
        let texture = texture_creator
            .load_texture("src/assets/car.png")
            .map_err(|e| e.to_string())
            .unwrap();

        let rotation_center = Point::new(self.rect.w as i32 / 2, self.rect.h as i32 / 2);

        canvas
            .copy_ex(
                &texture,
                None,
                Some(self.rect),
                self.angle,
                rotation_center,
                false,
                false,
            )
            .unwrap();
    }
    pub fn turn(&mut self) {
        match (self.direction, self.route) {
            (Direction::North, Route::Rigth) => {
                self.direction = Direction::West;
                self.security_rec = generate_rect(
                    self.direction,
                    (Point::new(self.rect.x, self.rect.y), self.route, self.angle),
                );
                self.angle = 360.;
            }
            (Direction::North, Route::Left) => {
                self.direction = Direction::East;
                self.security_rec = generate_rect(
                    self.direction,
                    (Point::new(self.rect.x, self.rect.y), self.route, self.angle),
                );
                self.angle = 180.;
            }
            (Direction::South, Route::Rigth) => {
                self.direction = Direction::East;
                self.security_rec = generate_rect(
                    self.direction,
                    (Point::new(self.rect.x, self.rect.y), self.route, self.angle),
                );
                self.angle = 180.;
            }
            (Direction::South, Route::Left) => {
                self.direction = Direction::West;
                self.security_rec = generate_rect(
                    self.direction,
                    (Point::new(self.rect.x, self.rect.y), self.route, self.angle),
                );
                self.angle = 360.;
            }
            (Direction::West, Route::Left) => {
                self.direction = Direction::North;
                self.security_rec = generate_rect(
                    self.direction,
                    (Point::new(self.rect.x, self.rect.y), self.route, self.angle),
                );
                self.angle = 270.;
            }
            (Direction::West, Route::Rigth) => {
                self.direction = Direction::South;
                self.security_rec = generate_rect(
                    self.direction,
                    (Point::new(self.rect.x, self.rect.y), self.route, self.angle),
                );
                self.angle = 90.;
            }
            (Direction::East, Route::Left) => {
                self.direction = Direction::South;
                self.security_rec = generate_rect(
                    self.direction,
                    (Point::new(self.rect.x, self.rect.y), self.route, self.angle),
                );
                self.angle = 90.;
            }
            (Direction::East, Route::Rigth) => {
                self.direction = Direction::North;
                self.security_rec = generate_rect(
                    self.direction,
                    (Point::new(self.rect.x, self.rect.y), self.route, self.angle),
                );
                self.angle = 270.;
            }
            _ => {}
        }
    }
    pub fn intersect(&self) -> bool {
        match (self.direction, self.route) {
            (Direction::North, Route::Rigth) => self.rect.top() == 300,
            (Direction::North, Route::Left) => self.rect.top() == 450,
            (Direction::South, Route::Rigth) => self.rect.bottom() == 600,
            (Direction::South, Route::Left) => self.rect.bottom() == 450,
            (Direction::West, Route::Rigth) => self.rect.left() == 550,
            (Direction::West, Route::Left) => self.rect.left() == 400,
            (Direction::East, Route::Rigth) => self.rect.left() == 300,
            (Direction::East, Route::Left) => self.rect.left() == 450,

            _ => false,
        }
    }

    pub fn collision(&mut self, vehicles: Vec<(Uuid, Rect)>) -> bool {
        let mut collision_detected = false;

        for (id, rect) in vehicles.iter() {
            // if self.id != *id {
            if !self.security_rec.intersection(*rect).is_none()
                || !rect.intersection(self.security_rec).is_none()
            {
                println!("approaching collision");
                collision_detected = true;
                break;
            }
            // }
        }

        // if collision_detected {
        //     self.velocity = 0;
        // } else {
        //     self.velocity = 2;
        // }
        collision_detected
    }

    pub fn is_out_of_windows(&self) -> bool {
        match self.direction {
            Direction::North => self.rect.y >= 900,
            Direction::South => self.rect.y <= 0,
            Direction::East => self.rect.x >= 900,
            Direction::West => self.rect.x <= 0,
        }
    }

    pub fn distance_to(&self, other: &Vehicles) -> f32 {
        let dx = self.rect.x - other.rect.x;
        let dy = self.rect.y - other.rect.y;
        ((dx * dx + dy * dy) as f32).sqrt()
    }
}
