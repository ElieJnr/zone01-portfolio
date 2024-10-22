mod road;
mod vehicle;

use rand::Rng;
use sdl2::{
    pixels::Color,
    rect::{Point, Rect},
};
use std::collections::HashMap;

use crate::{HEIGHT, WIDTH};

#[derive(Clone, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

fn random_direction() -> (i32, i32, Direction) {
    match rand::thread_rng().gen_range(0..4) {
        0 => (WIDTH as i32 / 2 + 5, HEIGHT as i32 - 45, Direction::North),
        1 => (0, HEIGHT as i32 / 2 + 5, Direction::East),
        2 => (WIDTH as i32 / 2 - 45, 0, Direction::South),
        _ => (WIDTH as i32 - 45, HEIGHT as i32 / 2 - 45, Direction::West),
    }
}

/// Junction between two points.
/// This will useful as it facilitates
/// the creation of more complex models
/// such as the road lines.
pub struct Line(Point, Point);

impl Line {
    /// As arguments, the new function will take the x and y
    /// coordinates of the two points that compose the line.
    pub fn new(x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        Self(Point::new(x1, y1), Point::new(x2, y2))
    }
}

/// This structure represents the map
/// onto which the simulation will
/// happen. It basically contains most of the
/// objects to be visualized in the simulation.
pub struct Road {
    lines: Vec<Line>,
    pub intersection: Rect,
    traffic_lights: HashMap<String, Rect>,
    current_light: String,
}

/// This is the only
/// element that will
/// perform translation
/// updates.
#[derive(Clone, PartialEq)]
pub struct Vehicle {
    pub rect: Rect,
    direction: Direction,
    pub speed: i32,
    color: Color,
    cross: bool,
}
