// use crate::models::color::Color;
// use std::fs::File;
// use std::io::{self, Write};

// pub struct PPMImage {
//     width: usize,
//     height: usize,
//     colors: Vec<Color>,
// }

// impl PPMImage {
//     pub fn new(width: usize, height: usize, background: Color) -> Self {
//         let colors = vec![background; width * height];
//         Self {
//             width,
//             height,
//             colors,
//         }
//     }

//     pub fn set_pixel_color(&mut self, x: usize, y: usize, color: Color) {
//         if x < self.width && y < self.height {
//             self.colors[y * self.width + x] = color;
//         }
//     }

//     pub fn save_as_ppm(&self, filename: &str) -> io::Result<()> {
//         let mut file = File::create(filename)?;

//         writeln!(file, "P3\n{} {} 255\n", self.width, self.height)?;

//         for pixel in &self.colors {
//             writeln!(file, "{}\n", pixel.to_ppm())?;
//         }

//         Ok(())
//     }
// }

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn test_new_ppm_image() {
//         let width = 2;
//         let height = 2;
//         let bg = Color::new(0.0, 0.0, 0.0);
//         let ppm_image = PPMImage::new(width, height, bg);

//         assert_eq!(ppm_image.width, width);
//         assert_eq!(ppm_image.height, height);
//         assert_eq!(ppm_image.colors.len(), width * height);
//         assert_eq!(ppm_image.colors[0], Color::new(0.0, 0.0, 0.0));
//     }

//     #[test]
//     fn test_set_pixel_color() {
//         let width = 2;
//         let height = 2;
//         let bg = Color::new(0.0, 0.0, 0.0);
//         let mut ppm_image = PPMImage::new(width, height, bg);
//         let color = Color::new(1.0, 0.0, 0.0);

//         ppm_image.set_pixel_color(1, 0, color);

//         assert_eq!(ppm_image.colors[1], color); // (1, 1) corresponds to index 3 in a 2x2 image
//     }

//     #[test]
//     fn test_save_as_ppm() {
//         let width = 500;
//         let height = 500;
//         let bg = Color::new(255.0, 255.0, 255.0);
//         let mut ppm_image = PPMImage::new(width, height, bg);
//         let color = Color::new(0.0, 0.0, 255.0);

//         ppm_image.set_pixel_color(0, 0, color);
//         ppm_image.set_pixel_color(1, 0, color);
//         ppm_image.set_pixel_color(0, 1, color);
//         ppm_image.set_pixel_color(1, 1, color);

//         let filename = "test_image1.ppm";
//         ppm_image.save_as_ppm(filename).unwrap();

//         let contents = std::fs::read_to_string(filename).unwrap();

//         let mut expected_contents = format!("P1\n{} {} 255\n\n", width, height);
//         for y in 0..height {
//             for x in 0..width {
//                 if (x == 0 && y == 0)
//                     || (x == 1 && y == 0)
//                     || (x == 0 && y == 1)
//                     || (x == 1 && y == 1)
//                 {
//                     expected_contents.push_str(&color.to_ppm());
//                 } else {
//                     expected_contents.push_str(&bg.to_ppm());
//                 }
//             }
//         }

//         assert_eq!(contents.trim(), expected_contents.trim());

//         // std::fs::remove_file(filename).unwrap();
//     }
// }



