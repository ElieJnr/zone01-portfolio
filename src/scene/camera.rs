// use crate::models::{ray::Ray, vector::Vec3};

// #[derive(Debug, Clone, Copy, PartialEq)]
// pub struct Camera {
//     pub position: Vec3,
//     pub direction: Vec3,
//     pub fov: f32,
//     pub aspect_ratio: f32,
// }


// impl Camera {

//     // génère un rayon (Ray) à partir des coordonnées x et ys
//     pub fn generate_ray(&self, x: f32, y: f32) -> Ray {
//         let aspect_ratio = self.aspect_ratio;
//         let fov_adjustment = (self.fov.to_radians() / 2.0).tan();
//         let sensor_x = ((2.0 * (x + 0.5) / aspect_ratio - 1.0) * fov_adjustment ) as f64;
//         let sensor_y = ((1.0 - 2.0 * (y + 0.5)) * fov_adjustment) as f64;

//         let direction = Vec3::new(sensor_x, sensor_y, -1.0).unit_vec3();
//         Ray::new(self.position, direction)
//     }

//     // permet de définir la position d'une caméra
//     pub fn set_position(&mut self, position: Vec3) {
//         self.position = position;
//     }

//     // permet de définir la direction d'une caméra
//     pub fn set_direction(&mut self, direction: Vec3) {
//         self.direction = direction;
//     }
// }