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
        let mut start = 300;
        let end = 600;
        while start <= end {
            match start {
                350 | 400 | 500 | 550 => {
                    let mut y = 0;
                    while y <= screen_size {
                        let line = Line::new(start, y, start, y + 10);
                        y += 20;
                        lines.push(line);
                    }
                }
                _ => {
                    let line = Line::new(start, 0, start, 900);
                    lines.push(line);
                }
            }

            start += 50;
        }

        start = 300;

        while start <= end {
            match start {
                350 | 400 | 500 | 550 => {
                    let mut x = 0;
                    while x <= screen_size {
                        let line = Line::new(x, start, x + 10, start);
                        x += 20;
                        lines.push(line);
                    }
                }
                _ => {
                    let line = Line::new(0, start, 900, start);
                    lines.push(line);
                }
            }

            start += 50;
        }

        let intersection = Rect::new(300, 300, 301, 301);
        Road {
            lines,
            intersection,
        }
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        canvas.set_draw_color(Color::WHITE);
        for line in self.lines.iter() {
            canvas.draw_line(line.0, line.1)?;
        }
        canvas.set_draw_color(Color::BLACK);
        canvas.fill_rect(self.intersection)?;
        Ok(())
    }
}
