use crate::render::rgb::RGB;

pub struct Config {
    pub highlight_colour: RGB,
    pub highlight_width: usize,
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
        }
    }
}
