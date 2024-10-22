extern crate sdl2;

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;
use sdl2::EventPump;
use std::time::Duration;

const WIDTH: u32 = 900;
const HEIGHT: u32 = 900;
const TITLE: &str = "SMART ROAD";

pub fn window() -> (Canvas<Window>, EventPump) {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window(TITLE, WIDTH, HEIGHT)
        .position_centered()
        .build()
        .unwrap();

    let canvas = window.into_canvas().build().unwrap();
    let event_pump = sdl_context.event_pump().unwrap();
    (canvas, event_pump)
}

fn line(canvas: &mut Canvas<Window>) {
    canvas.set_draw_color(Color::WHITE);

    let mut vertical = 300;
    while vertical <= 600 {
        canvas.draw_line((vertical, 0), (vertical, 900)).unwrap();
        vertical += 150;
    }

    let mut horizontal = 300;
    while horizontal <= 600 {
        canvas
            .draw_line((0, horizontal), (900, horizontal))
            .unwrap();
        horizontal += 150;
    }
}

fn middle_line_y(canvas: &mut Canvas<Window>) {
    canvas.set_draw_color(Color::WHITE);
    let gap = 20;
    let mut horizontal = 350;
    while horizontal <= 550 {
        let mut y = 0;
        while y <= HEIGHT as i32 {
            canvas
                .draw_line((horizontal, y), (horizontal, y + 10))
                .unwrap();
            y += gap;
        }
        horizontal += 50;
    }
}

fn middle_line_x(canvas: &mut Canvas<Window>) {
    canvas.set_draw_color(Color::WHITE);
    let gap = 20;
    let mut vertical = 350;
    while vertical <= 550 {
        let mut x = 0;
        while x <= HEIGHT as i32 {
            canvas.draw_line((x, vertical), (x + 10, vertical)).unwrap();
            x += gap;
        }
        vertical += 50;
    }
}

fn intersection(canvas: &mut Canvas<Window>) {
    canvas.set_draw_color(Color::BLACK);
    canvas.fill_rect(Rect::new(300, 300, 301, 301)).unwrap();
}

pub fn event_loop() {
    let (mut canvas, mut event_pump) = window();
    'running: loop {
        canvas.set_draw_color(Color::BLACK);
        canvas.clear();
        line(&mut canvas);
        middle_line_y(&mut canvas);
        middle_line_x(&mut canvas);
        intersection(&mut canvas);

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                _ => {}
            }
        }
        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}
