use rt::{check_options, utils::settings::RenderSettings};

fn main() {
    let settings = RenderSettings::new(500, 3.0 / 2.0, 50, 50);
    check_options(&settings);
}


