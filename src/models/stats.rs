#[derive(Debug,Clone, Copy,PartialEq)]
pub struct Stats {
    pub car_count: usize,
    pub car_passed: u32,
    pub max_speed: u8,
    pub min_speed: u8,
    pub max_time: u8,
    pub min_time: u8,
    pub close_call: u8,
    pub collision: u8,
    pub is_open: bool
}


impl Stats {
    pub fn new() -> Stats{
        Stats{
            car_count: 0,
            car_passed: 0,
            max_speed: 0,
            min_speed: 0,
            max_time:0,
            min_time:0,
            close_call: 0,
            collision: 0,
            is_open: false
        }
    }
}


