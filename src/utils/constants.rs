pub use std::f64::consts::PI;
pub use std::f64::INFINITY;

use rand::Rng;
/// Converts degrees to radians.
pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}
/// Generates a random double value between [0.0, 1.0[.
pub fn random_double() -> f64 {
    rand::thread_rng().gen()
}
/// Generates a random floating-point number within the specified range [min, max[.
pub fn random_double_range(min: f64, max: f64) -> f64 {
    min + (max - min) * random_double()
}
/// Clamps the given value `x` between [min, max[.
pub fn clamp(x: f64, min: f64, max: f64) -> f64 {
    x.clamp(min, max)
}