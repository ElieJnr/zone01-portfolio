mod display;
mod events;

use crate::{
    models::{Road, Vehicle},
};
use sdl2::{render::Canvas, video::Window, EventPump};
use std::time::Instant;

pub struct Interface {
    canvas: Canvas<Window>,
    event_pump: EventPump,
    road: Road,
    vehicles: Vec<Vehicle>,
    last_light_change: Instant,
}

impl Interface {}
