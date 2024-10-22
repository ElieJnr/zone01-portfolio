use sdl2::{
    pixels::Color,
    rect::{Point, Rect},
    render::Canvas,
    video::Window,
};

pub struct Line(Point, Point);

impl Line {
    pub fn new(x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        Self(Point::new(x1, y1), Point::new(x2, y2))
    }
}

pub struct Road {
    pub lines: Vec<Line>,
    pub intersection: Rect,
}

impl Road {
    pub fn new(screen_size: i32) -> Self {
        let mut lines = Vec::new();
        const START: i32 = 300;
        const END: i32 = 600;
        const INTERVAL: i32 = 50;
        const DASHED_INTERVAL: i32 = 20;
        const DASH_SIZE: i32 = 10;

        let mut add_lines = |start: i32, length: i32, is_dashed: bool, horizontal: bool| {
            let mut pos = 0;
            while pos <= length {
                let (x1, y1, x2, y2) = if horizontal {
                    (
                        pos,
                        start,
                        pos + if is_dashed { DASH_SIZE } else { length },
                        start,
                    )
                } else {
                    (
                        start,
                        pos,
                        start,
                        pos + if is_dashed { DASH_SIZE } else { length },
                    )
                };
                lines.push(Line::new(x1, y1, x2, y2));
                pos += if is_dashed { DASHED_INTERVAL } else { length };
            }
        };

        for start in (START..=END).step_by(INTERVAL as usize) {
            let is_dashed = matches!(start, 350 | 400 | 500 | 550);
            add_lines(start, screen_size, is_dashed, false);
            add_lines(start, screen_size, is_dashed, true);
        }

        let intersection = Rect::new(
            START,
            START,
            (END - START + 1) as u32,
            (END - START + 1) as u32,
        );
        Road {
            lines,
            intersection,
        }
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        canvas.set_draw_color(Color::WHITE);
        for line in &self.lines {
            canvas.draw_line(line.0, line.1)?;
        }
        canvas.set_draw_color(Color::BLACK);
        canvas.fill_rect(self.intersection)?;
        Ok(())
    }
}
