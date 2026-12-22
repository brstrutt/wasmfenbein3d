use crate::state::world::{painting::Painting, walls::WallCollision};

use super::{column_segment::ColumnSegment, rasterised_wall_column::RasterisedWallColumn};

pub struct RenderPlan<'a> {
    pub segments: Vec<ColumnSegment<'a>>,
}

impl<'a> RenderPlan<'a> {
    pub fn create(
        nearest_wall_intersection: &WallCollision<'a>,
        rasterised_wall: &RasterisedWallColumn,
        paintings: &Vec<&'a Painting>,
        selected_painting_ids: &Vec<String>,
    ) -> Self {
        let mut segment_start_y: isize = 0;
        let mut segments = vec![];
        for painting in paintings {
            // Calculate the current painting's top and bottom in screen space
            let painting_top_screen_space =
                rasterised_wall.wall_y_to_screen_y(painting.top_left_corner.y);
            let painting_bottom_screen_space =
                rasterised_wall.wall_y_to_screen_y(painting.bottom_right_corner.y);

            // Calculate the first and last positions on the painting itself that will be rendered in this segment
            let texture_space_y_increment = painting.texture.height_f64()
                / (painting_bottom_screen_space - painting_top_screen_space) as f64;

            let texture_space_start_y = if painting_top_screen_space > segment_start_y {
                // If there is space before the current painting that currently doesn't have a segment in it, insert a wall segment in that gap
                segments.push(ColumnSegment::new_wall_segment(
                    segment_start_y.clone(),
                    painting_top_screen_space,
                    nearest_wall_intersection,
                    &rasterised_wall,
                ));
                segment_start_y = painting_top_screen_space;
                0.0
            } else {
                (segment_start_y - painting_top_screen_space) as f64 * texture_space_y_increment
            };

            // If there is space for another segment in the render plan, add a segment containing this painting
            if painting_bottom_screen_space > segment_start_y {
                let screen_space_end_y =
                    painting_bottom_screen_space.min(rasterised_wall.bottom_pixel as isize);
                let painting_is_selected = selected_painting_ids.contains(&painting.id);
                let texture_space_x = (rasterised_wall.wall_x_pos - painting.top_left_corner.x)
                    * painting.texture.width_f64()
                    / painting.width;

                segments.push(ColumnSegment {
                    texture: painting.texture.as_ref().as_ref(),
                    screen_space_end_y: painting_bottom_screen_space as usize,
                    texture_space_x: texture_space_x,
                    texture_space_start_y: texture_space_start_y,
                    texture_space_y_increment,
                    should_highlight: painting_is_selected,
                    painting_id: painting.id.clone(),
                });
                segment_start_y = screen_space_end_y;
            }
        }

        // Add a final wall segment to cover the rest of the wall space between the bottom of the last segment and the bottom of the wall
        if segment_start_y < rasterised_wall.bottom_pixel {
            segments.push(ColumnSegment::new_wall_segment(
                segment_start_y,
                rasterised_wall.bottom_pixel,
                nearest_wall_intersection,
                &rasterised_wall,
            ));
        }

        Self { segments }
    }
}
