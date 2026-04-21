use crate::models::ray::Ray;
use super::hit::{IntersectionRecord, Object};

#[derive(Default)]
pub struct SceneObjects {
    objects: Vec<Box<dyn Object>>, 
}

impl SceneObjects {
    pub fn new() -> SceneObjects {
        Default::default()
    }

    pub fn add(&mut self, object: Box<dyn Object>) {
        self.objects.push(object);
    }
}

impl Object for SceneObjects {
    /// Vérifie si le rayon intersecte un quelconque objet de la liste.
    fn hit(&self, ray: &Ray, min_distance: f64, max_distance: f64, record_intersection: &mut IntersectionRecord) -> bool {
        let mut temp_record = IntersectionRecord::new();
        let mut closest_distance = max_distance;
        let mut found_intersection = false;

        for object in &self.objects {
            if object.hit(ray, min_distance, closest_distance, &mut temp_record) {
                found_intersection = true;
                closest_distance = temp_record.distance;
                *record_intersection = temp_record.clone();
            }
        }

        found_intersection
    }
}
