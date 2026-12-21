use crate::{render::texel_provider::TexelProvider, state::world::walls::WallCollision};

use super::rasterised_wall_column::RasterisedWallColumn;

pub struct ColumnSegment<'a> {
    pub texture: &'a dyn TexelProvider,
    pub screen_space_end_y: usize,
    pub texture_space_x: f64,
    pub texture_space_start_y: f64,
    pub texture_space_y_increment: f64,
    pub should_highlight: bool,
    pub painting_id: String,
}

impl<'a> ColumnSegment<'a> {
    pub fn new_wall_segment(
        top_pixel: isize,
        bottom_pixel: isize,
        nearest_wall_intersection: &WallCollision<'a>,
        rasterised_wall: &RasterisedWallColumn,
    ) -> Self {
        let texture = nearest_wall_intersection.wall.texture.as_ref();
        Self {
            texture: texture.as_ref(),
            screen_space_end_y: bottom_pixel as usize,
            texture_space_x: rasterised_wall.wall_texture_space_x,
            texture_space_start_y: rasterised_wall.screen_y_to_wall_y(top_pixel)
                * texture.height_f64()
                / nearest_wall_intersection.wall.height_metres,
            texture_space_y_increment: rasterised_wall.wall_texture_space_y_increment,
            should_highlight: false,
            painting_id: String::from(""),
        }
    }
}
