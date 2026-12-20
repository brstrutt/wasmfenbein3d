pub mod rgb;
pub mod rgbv;

pub trait Colour {
    fn at_brightness_as_rgb(&self, brightness: usize) -> &rgb::RGB;
}
