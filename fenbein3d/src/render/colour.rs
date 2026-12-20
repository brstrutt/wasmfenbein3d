pub mod distance_to_brightness_level;
pub mod rgb;
pub mod rgb_brightness_lookup_table;
pub mod rgb_palette;
pub mod rgbv;

pub trait Colour {
    fn at_brightness_as_rgb(&self, brightness: usize) -> &rgb::RGB;
}
