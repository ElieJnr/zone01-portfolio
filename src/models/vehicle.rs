use std::time::Instant;

use sdl2::image::LoadTexture;
use sdl2::rect::{Point, Rect};
use sdl2::render::Canvas;
use sdl2::video::Window;
use uuid::Uuid;

use crate::utils::utils_f::{generate_rect, generate_top, randomize_position};

use super::roads::SCREEN_SIZE;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}
const START: i32 = 300;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Route {
    Rigth,
    Ahead,
    Left,
}

#[derive(Debug, Clone, Copy)]
pub struct Vehicles {
    pub id: Uuid,
    pub security_rec: Rect,
    pub starting_point: Point,
    pub rect: Rect,
    pub direction: Direction,
    pub route: Route,
    pub angle: f64,
    pub velocity: i32,
    pub entry_time: Instant,
    pub pass_intersection: bool,
    pub has_turned: bool,
    pub top_of_car: Rect,
}

impl Vehicles {
    pub fn new(direction: Direction, rand: bool) -> Self {
        let position = randomize_position(direction, rand);
        Vehicles {
            id: Uuid::new_v4(),
            security_rec: generate_rect(direction, position),
            starting_point: position.0,
            rect: Rect::new(position.0.x, position.0.y, 40, 40),
            top_of_car: generate_top(direction, position),
            direction,
            route: position.1,
            angle: position.2,
            velocity: 2,
            entry_time: Instant::now(),
            pass_intersection: false,
            has_turned: false,
        }
    }

    pub fn update_position(&mut self) {
        match self.direction {
            Direction::East => {
                if self.rect.x < 940 {
                    self.security_rec.offset(self.velocity, 0);
                    self.rect.offset(self.velocity, 0);
                }
            }
            Direction::North => {
                if self.rect.y < 940 {
                    self.security_rec.offset(0, self.velocity);
                    self.rect.offset(0, self.velocity);
                }
            }
            Direction::South => {
                if self.rect.y > -40 {
                    self.security_rec.offset(0, -self.velocity);
                    self.rect.offset(0, -self.velocity);
                }
            }
            Direction::West => {
                if self.rect.x > -40 {
                    self.security_rec.offset(-self.velocity, 0);
                    self.rect.offset(-self.velocity, 0);
                }
            }
        }
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>) {
        let texture_creator = canvas.texture_creator();
        let texture = texture_creator.load_texture("src/assets/car.png").unwrap();

        let rotation_center =
            Point::new(self.rect.width() as i32 / 2, self.rect.height() as i32 / 2);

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

    pub fn intersect(&self) -> bool {
        if self.has_turned {
            return false;
        }

        match (self.direction, self.route) {
            (Direction::North, Route::Rigth) => self.rect.top() >= 298 && self.rect.top() <= 302,
            (Direction::North, Route::Left) => self.rect.top() >= 448 && self.rect.top() <= 452,
            (Direction::South, Route::Rigth) => {
                self.rect.bottom() >= 598 && self.rect.bottom() <= 602
            }
            (Direction::South, Route::Left) => {
                self.rect.bottom() >= 448 && self.rect.bottom() <= 452
            }
            (Direction::West, Route::Rigth) => self.rect.left() >= 548 && self.rect.left() <= 552,
            (Direction::West, Route::Left) => self.rect.left() >= 398 && self.rect.left() <= 402,
            (Direction::East, Route::Rigth) => self.rect.left() >= 298 && self.rect.left() <= 302,
            (Direction::East, Route::Left) => self.rect.left() >= 448 && self.rect.left() <= 452,
            _ => false,
        }
    }

    pub fn turn(&mut self) {
        if self.has_turned {
            return;
        }

        let (new_direction, new_angle) = match (self.direction, self.route) {
            (Direction::North, Route::Rigth) => (Direction::West, 360.),
            (Direction::North, Route::Left) => (Direction::East, 180.),
            (Direction::South, Route::Rigth) => (Direction::East, 180.),
            (Direction::South, Route::Left) => (Direction::West, 360.),
            (Direction::West, Route::Left) => (Direction::North, 270.),
            (Direction::West, Route::Rigth) => (Direction::South, 90.),
            (Direction::East, Route::Left) => (Direction::South, 90.),
            (Direction::East, Route::Rigth) => (Direction::North, 270.),
            _ => return,
        };

        // Ajuster la position exactement au point de tournant
        match self.direction {
            Direction::North => {
                if self.route == Route::Rigth {
                    self.rect.set_y(300);
                } else {
                    self.rect.set_y(450);
                }
            }
            Direction::South => {
                if self.route == Route::Rigth {
                    self.rect.set_y(self.rect.y() - (self.rect.bottom() - 600));
                } else {
                    self.rect.set_y(self.rect.y() - (self.rect.bottom() - 450));
                }
            }
            Direction::West => {
                if self.route == Route::Rigth {
                    self.rect.set_x(550);
                } else {
                    self.rect.set_x(400);
                }
            }
            Direction::East => {
                if self.route == Route::Rigth {
                    self.rect.set_x(300);
                } else {
                    self.rect.set_x(450);
                }
            }
        }

        self.direction = new_direction;
        self.angle = new_angle;
        self.security_rec = generate_rect(
            self.direction,
            (Point::new(self.rect.x, self.rect.y), self.route, self.angle),
        );
        self.has_turned = true;
    }

    pub fn detect_collision(
        &mut self,
        all_positions: &Vec<(Uuid, Rect, Rect, Direction, Route)>,
    ) -> bool {
        let mut collision_detected = false;
        for (other_id, other_rect, _, _, _) in all_positions {
            if self.id != *other_id {
                if self.security_rec.has_intersection(*other_rect) {
                    collision_detected = true;
                    break;
                }
            }
        }
        collision_detected
    }
    pub fn hard_collision(
        &mut self,
        all_positions: &Vec<(Uuid, Rect, Rect, Direction, Route)>,
    ) -> (bool, bool) {
        let mut hard_collision_detected = false;
        let mut too_close = false;
        let distance_threshold = 50.0;
        for (other_id, _, other_rect, _, _) in all_positions {
            if self.id != *other_id {
                let self_center = self.rect.center();
                let other_center = other_rect.center();
                let dx = (self_center.x - other_center.x).pow(2) as f32;
                let dy = (self_center.y - other_center.y).pow(2) as f32;
                let distance = (dx + dy).sqrt();
                if self.security_rec.has_intersection(*other_rect) {
                    if distance < distance_threshold {
                        too_close = true
                    }
                    hard_collision_detected = true;

                    break;
                }
            }
        }
        (hard_collision_detected, too_close)
    }

    pub fn crash(&self, all_positions: &Vec<(Uuid, Rect, Rect, Direction, Route)>) -> bool {
        let mut crash = false;
        for (other_id, _, other_rect, direction, route) in all_positions {
            if self.id != *other_id {
                if self.rect.has_intersection(*other_rect) {
                    println!(
                        "crash between {:?} and route {:?} and {:?} with route {:?}",
                        self.direction, self.route, direction, route
                    );
                    crash = true;
                    break;
                }
            }
        }
        crash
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

    pub fn controle_for_left(&mut self) -> bool {
        let mut inter = false;
        let intersection = Rect::new(START, START, (START + 1) as u32, (START + 1) as u32);
        if self.security_rec.has_intersection(intersection) && self.route == Route::Left {
            inter = true;
        }
        inter
    }

    pub fn already_occupied(
        &self,
        all_positions: &Vec<(Uuid, Rect, Rect, Direction, Route)>,
    ) -> bool {
        let intersection = Rect::new(START, START, (START + 1) as u32, (START + 1) as u32);
        let mut vehicle_in_intersection = false;
        for (id, _, rect, direction, route) in all_positions {
            if rect.has_intersection(intersection)
                && *id != self.id
                && *direction != self.direction
                && *route == Route::Left
            {
                vehicle_in_intersection = true
            }
        }
        vehicle_in_intersection
    }

    pub fn in_intersection(&self) -> bool {
        let intersection = Rect::new(START, START, (START + 1) as u32, (START + 1) as u32);
        self.rect.has_intersection(intersection)
    }

    pub fn priority(&self, all_positions: &Vec<(Uuid, Rect, Rect, Direction, Route)>) -> bool {
        let intersection = Rect::new(START, START, (START + 1) as u32, (START + 1) as u32);
        let mut priority = false;

        if self.already_occupied(all_positions) {
            return false;
        }

        match self.direction {
            Direction::North => {
                priority = true;
            }
            Direction::South => {
                priority = !all_positions
                    .iter()
                    .any(|(_, other_rect, _, direction, route)| {
                        *direction == Direction::North
                            && other_rect.has_intersection(intersection)
                            && *route == Route::Left
                    });
            }
            Direction::West => {
                priority = !all_positions
                    .iter()
                    .any(|(_, other_rect, _, direction, route)| {
                        (*direction == Direction::North || *direction == Direction::South)
                            && other_rect.has_intersection(intersection)
                            && *route == Route::Left
                    });
            }
            Direction::East => {
                priority = !all_positions
                    .iter()
                    .any(|(_, other_rect, _, direction, route)| {
                        (*direction == Direction::North
                            || *direction == Direction::South
                            || *direction == Direction::West)
                            && other_rect.has_intersection(intersection)
                            && *route == Route::Left
                    });
            }
        }

        priority
    }

    pub fn has_left_intersection(&self) -> bool {
        if !self.pass_intersection {
            return false;
        }

        let mid_width = SCREEN_SIZE / 2;

        let intersection_x_min = (mid_width - 150) as i32;
        let intersection_x_max = (mid_width + 150) as i32;
        let intersection_y_min = (mid_width - 150) as i32;
        let intersection_y_max = (mid_width + 150) as i32;

        let is_now_outside_intersection = self.rect.x < intersection_x_min
            || self.rect.x > intersection_x_max
            || self.rect.y < intersection_y_min
            || self.rect.y > intersection_y_max;

        is_now_outside_intersection
    }

    pub fn top_touch(&self, all_positions: &Vec<(Uuid, Rect, Rect, Direction, Route)>) -> bool {
        let mut touch_another_car = false;
        for (other_id, rect, other_rect, _, _) in all_positions {
            if self.id != *other_id {
                if self.top_of_car.has_intersection(*other_rect)
                    || self.top_of_car.has_intersection(*rect)
                {
                    touch_another_car = true;
                    break;
                }
            }
        }
        touch_another_car
    }
    pub fn ahead_in_intersection(
        &self,
        all_positions: &Vec<(Uuid, Rect, Rect, Direction, Route)>,
    ) -> bool {
        let mut ahead_in = false;
        let intersection = Rect::new(START, START, (START + 1) as u32, (START + 1) as u32);

        for (id, _, rect, direction, route) in all_positions {
            if rect.has_intersection(intersection)
                && *id != self.id
                && *direction != self.direction
                && *route == Route::Ahead
            {
                ahead_in = true
            }
        }
        ahead_in
    }
}
