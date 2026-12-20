use crate::render::colour::rgb::RGB;
use std::f64::consts::PI;

pub struct Config {
    pub highlight_colour: RGB,
    pub highlight_width: usize,
    pub wall_height_metres: f64,
    pub camera_height_m: f64,
    pub camera_horizontal_fov_radians: f64,
    pub camera_vertical_fov_radians: f64,
}

impl Config {
    pub fn default() -> Self {
        Self {
            highlight_colour: RGB {
                red: 96,
                green: 200,
                blue: 63,
            },
            highlight_width: 2,
            wall_height_metres: 2.0,
            camera_height_m: 1.0,
            camera_horizontal_fov_radians: PI * (45.0 / 180.0),
            camera_vertical_fov_radians: PI * (45.0 / 180.0),
        }
    }
}
