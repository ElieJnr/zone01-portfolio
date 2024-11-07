use crate::models::vector::Point3;

pub struct Sphere {
    center: Point3,
    radius: f64,
}
 
impl Sphere {
    pub fn new(cen: Point3, r: f64) -> Sphere {
        Sphere {
            center: cen,
            radius: r,
        }
    }
}