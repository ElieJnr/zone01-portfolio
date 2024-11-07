use super::vector::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        return Self {
            origin,
            direction: direction.unit_vec3(),
        };
    }

    pub fn point_at_param(&self, t: f64){
        self.origin.add(self.direction.multiply(t));
    }
}
