use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub car_count: usize,
    pub car_passed: usize,
    pub max_speed: u8,
    pub min_speed: u8,
    pub max_time: Option<Duration>,
    pub min_time: Option<Duration>,
    pub close_call: u32,
    pub collision: u8,
    pub time_in_intersect: Option<Duration>,
    pub is_open: bool,
}

impl Stats {
    pub fn new() -> Stats {
        Stats {
            car_count: 0,
            car_passed: 0,
            max_speed: 0,
            min_speed: 0,
            max_time: None,
            min_time: None,
            close_call: 0,
            collision: 0,
            time_in_intersect: None,
            is_open: false,
        }
    }
}
