use std::rc::Rc;

use crate::{primitives::point2d::Point2D, render::texel_provider::TexelProvider};

pub struct Painting {
    pub id: String,
    pub texture: Rc<Box<dyn TexelProvider>>,
    pub top_left_corner: Point2D,
    pub bottom_right_corner: Point2D,
    pub width: f64,
    pub height: f64,
    pub interactable: bool,
}

impl Painting {
    pub fn new_to_scale(
        id: &str,
        texture: &Rc<Box<dyn TexelProvider>>,
        top_left_corner: Point2D,
        interactable: bool,
        wall_height_metres: f64,
    ) -> Self {
        let bottom = wall_height_metres - top_left_corner.y;

        let painting_height = bottom - top_left_corner.y;

        let painting_width_wallspace =
            texture.width() as f64 * painting_height / texture.height() as f64;

        let right = painting_width_wallspace + top_left_corner.x;

        let bottom_right_corner = Point2D::new(right, bottom);

        Painting::new(
            id,
            texture,
            top_left_corner,
            bottom_right_corner,
            interactable,
        )
    }

    pub fn new(
        id: &str,
        texture: &Rc<Box<dyn TexelProvider>>,
        top_left_corner: Point2D,
        bottom_right_corner: Point2D,
        interactable: bool,
    ) -> Self {
        let size = bottom_right_corner - top_left_corner;
        Painting {
            id: String::from(id),
            texture: texture.clone(),
            top_left_corner,
            bottom_right_corner,
            width: size.x,
            height: size.y,
            interactable,
        }
    }
}
