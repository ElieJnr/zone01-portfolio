use sdl2::image::LoadTexture;
use sdl2::rect::Rect;
use sdl2::{render::Canvas, video::Window};

use crate::models::roads::SCREEN_SIZE;

pub fn draw_map(canvas: &mut Canvas<Window>) {
    let texture_creator = canvas.texture_creator();
    let texture = texture_creator.load_texture("src/assets/map.png").unwrap();
    let map = Rect::new(0, 0, SCREEN_SIZE, SCREEN_SIZE);

    canvas.copy(&texture, None, Some(map)).unwrap();
}
