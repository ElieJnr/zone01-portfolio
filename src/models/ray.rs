// Moteur de rendu principal

use crate::scene::light::Light;
use crate::scene::objects::hit::{HitRecord, Hittable};

use super::vector::{Point3, Vec3};
use super::{color::*, constants};

// use crate::{models::color::Color, scene::objects::point::{unit_vector, Point3, Vec3}};

#[derive(Default)]
pub struct Ray {
    orig: Point3,
    dir: Vec3,
}

impl Ray {
    pub fn new(origin: Point3, direction: Vec3) -> Ray {
        Ray {
            orig: origin,
            dir: direction,
        }
    }

    pub fn origin(&self) -> Point3 {
        self.orig
    }

    pub fn direction(&self) -> Vec3 {
        self.dir
    }

    pub fn at(&self, t: f64) -> Point3 {
        self.orig + t * self.dir
    }

    pub fn ray_color(&self, world: &dyn Hittable, light: &Light, depth: i32) -> Color {
        // If we've exceeded the ray bounce limit, no more light is gathered
        if depth <= 0 {
            return Color::default();
        }
        let mut rec = HitRecord::new();
        if world.hit(self, 0.001, constants::INFINITY, &mut rec) {
            let mut attenuation = Color::default();
            let mut scattered = Ray::default();
            let light_color = light.diffuse(rec.p, rec.normal);

            // Ombres
            let light_dir = (light.position - rec.p).unit_vector();
            let shadow_ray = Ray::new(rec.p, light_dir);
            let shadow_hit = world.hit(&shadow_ray, 0.001, constants::INFINITY, &mut rec);

            if rec
                .mat
                .as_ref()
                .unwrap()
                .scatter(self, &rec, &mut attenuation, &mut scattered)
                && !shadow_hit
            {
                return attenuation * light_color * scattered.ray_color(world, light, depth - 1);
            }
            return Color::new(0.0, 0.0, 0.0);
        }
        let unit_direction = self.direction().unit_vector();
        let t = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - t) * Color::new(1.0, 1.0, 1.0) + t * Color::new(0.5, 0.7, 1.0)
    }
}
