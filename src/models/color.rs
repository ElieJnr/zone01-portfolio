// #[derive(Debug, Clone, Copy, PartialEq)]
// pub struct Color {
//     pub r: f64,
//     pub g: f64,
//     pub b: f64,
// }

// impl Color {
//     pub fn new(r: f64, g: f64, b: f64) -> Self {
//         Self { r, g, b }
//     }

//     pub fn intensity(&self, degre: f64) -> Color {
//         Color {
//             r: (self.r * degre).clamp(0.0, 1.0),
//             g: (self.g * degre).clamp(0.0, 1.0),
//             b: (self.b * degre).clamp(0.0, 1.0),
//         }
//     }

//     pub fn to_ppm(&self) -> String {
//         let r = (self.r * 255.0).round() as u8;
//         let g = (self.g * 255.0).round() as u8;
//         let b = (self.b * 255.0).round() as u8;
//         format!("{} {} {}", r, g, b)
//     }
// }


use std::io::Write;

use super::vector::Vec3;
 

 
// Type alias
pub type Color = Vec3;
 
pub fn write_color(out: &mut impl Write, pixel_color: Color) {
    // Write the translated [0, 255] value of each color component
    let r = (255.999 * pixel_color.x()) as i32;
    let g = (255.999 * pixel_color.y()) as i32;
    let b = (255.999 * pixel_color.z()) as i32;
    writeln!(out, "{} {} {}", r, g, b).expect("writing color");
}





