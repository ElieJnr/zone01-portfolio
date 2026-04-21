#[derive(Clone, Copy)]
pub struct RenderSettings {
    pub aspect_ratio: f64,
    pub image_width: i32,
    pub image_height: i32,
    pub samples_per_pixel: i32,
    pub max_depth: i32,
}

impl RenderSettings {
    pub fn new(image_width: i32, aspect_ratio: f64, samples_per_pixel: i32, max_depth: i32) -> Self {
        let image_height = (image_width as f64 / aspect_ratio) as i32;
        RenderSettings {
            aspect_ratio,
            image_width,
            image_height,
            samples_per_pixel,
            max_depth,
        }
    }
}
