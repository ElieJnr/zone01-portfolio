use rand::Rng;
use sdl2::image::{self, InitFlag, LoadTexture};
use sdl2::rect::{Point, Rect};
use sdl2::render::Canvas;
use sdl2::video::Window;

#[derive(Debug, Clone, Copy)]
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
    pub starting_point: Point,
    pub rect: Rect,
    pub direction: Direction,
    pub route: Route,
    pub angle: f64,
}

impl Vehicles {
    pub fn new(direction: Direction, rand: bool) -> Self {
        let position = randomize_position(direction, rand);

        Vehicles {
            starting_point: position.0,
            rect: Rect::new(position.0.x, position.0.y, 40, 40),
            direction,
            route: position.1,
            angle: position.2,
        }
    }

    pub fn update_position(&mut self) {
        match self.direction {
            Direction::East => {
                if self.rect.x < 900 {
                    self.rect.x += 1;
                }
            }
            Direction::North => {
                if self.rect.y < 900 {
                    self.rect.y += 1;
                }
            }
            Direction::South => {
                if self.rect.y > 0 {
                    self.rect.y -= 1;
                }
            }
            Direction::West => {
                if self.rect.x > 0 {
                    self.rect.x -= 1;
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

    pub fn drive(self) {}
}

pub fn randomize_position(direction: Direction, rand: bool) -> (Point, Route, f64) {
    let mut rng = rand::thread_rng();
    let i = rng.gen_range(0..3);
    let mut new_direction = direction;
    if rand {
        let all_direction = [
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
                (Point::new(0, 455), Route::Rigth, 180.),
                (Point::new(0, 505), Route::Ahead, 180.),
                (Point::new(0, 555), Route::Left, 180.),
            ];
            all_position[i]
        }
        Direction::North => {
            let all_position = [
                (Point::new(305, 0), Route::Rigth, 270.),
                (Point::new(355, 0), Route::Ahead, 270.),
                (Point::new(405, 0), Route::Left, 270.),
            ];
            all_position[i]
        }
        Direction::South => {
            let all_position = [
                (Point::new(455, 850), Route::Rigth, 90.),
                (Point::new(505, 850), Route::Ahead, 90.),
                (Point::new(555, 850), Route::Left, 90.),
            ];
            all_position[i]
        }
        Direction::West => {
            let all_position = [
                (Point::new(850, 305), Route::Rigth, 0.),
                (Point::new(850, 355), Route::Ahead, 0.),
                (Point::new(850, 405), Route::Left, 0.),
            ];
            all_position[i]
        }
    }
}
