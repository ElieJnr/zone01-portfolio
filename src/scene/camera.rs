use crate::{
    models::{
        ray::Ray,
        vector::{Point3, Vec3},
    },
    utils::constants::*,
};

pub struct Camera {
    origin: Point3,
    lower_left: Point3,
    horizontal: Vec3,
    vertical: Vec3,
    u: Vec3,
    v: Vec3,
    lens_radius: f64,
}

impl Camera {
    pub fn new(
        position: Point3,    // Position de la caméra
        target: Point3,      // Point sur lequel la caméra regarde
        up: Vec3,            // Vecteur vers le haut
        fov: f64,            // Champ de vision vertical en degrés
        aspect_ratio: f64,   // Rapport d'aspect de l'image
        aperture: f64,       // Ouverture de l'objectif
        focus_distance: f64, // Distance de mise au point
    ) -> Camera {
        let theta = degrees_to_radians(fov); // Conversion du champ de vision en radians
        let half_height = f64::tan(theta / 2.0);
        let viewport_height = 2.0 * half_height;
        let viewport_width = aspect_ratio * viewport_height;

        let w = Vec3::unit_vector(position - target); // Direction de la caméra vers le point cible
        let u = Vec3::unit_vector(Vec3::cross(up, w)); // Vecteur horizontal, perpendiculaire à w
        let v = Vec3::cross(w, u); // Vecteur vertical, perpendiculaire à w et u

        let origin = position;
        let horizontal = focus_distance * viewport_width * u; // Largeur de la fenêtre de projection à la distance de mise au point
        let vertical = focus_distance * viewport_height * v; // Hauteur de la fenêtre de projection à la distance de mise au point
        let lower_left = origin - horizontal / 2.0 - vertical / 2.0 - focus_distance * w; // Coin inférieur gauche de la fenêtre

        let lens_radius = aperture / 2.0; // Rayon de l'objectif

        Camera {
            origin,
            lower_left,
            horizontal,
            vertical,
            u,
            v,
            lens_radius,
        }
    }

    // Génère un rayon en fonction des coordonnées
    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let rd = self.lens_radius * Vec3::random_in_unit_disk();
        let offset = self.u * rd.x() + self.v * rd.y();

        Ray::new(
            self.origin + offset,
            self.lower_left + s * self.horizontal + t * self.vertical - self.origin - offset, // Direction du rayon ajustée
        )
    }
}
