use super::colour::Colour;

pub trait TexelProvider {
    fn get_texel(&self, x: isize, y: isize) -> &dyn Colour;
    fn is_on_edge(&self, x: isize, y: isize) -> bool;

    fn width(&self) -> usize;
    fn width_f64(&self) -> &f64;

    fn height(&self) -> usize;
    fn height_f64(&self) -> &f64;
}
