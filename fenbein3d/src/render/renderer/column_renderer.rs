use rasterised_wall_column::RasterisedWallColumn;

use crate::{
    primitives::{point2d::Point2D, ray2d::Ray2D},
    render::{
        colour::distance_to_brightness_level::distance_to_brightness_level,
        screen_buffer::ScreenBuffer, texel_provider::TexelProvider,
    },
    state::{
        camera::Camera,
        config::Config,
        world::{painting::Painting, walls::WallCollision},
    },
};

pub mod get_wall_collisions;
mod rasterised_wall_column;

pub struct ColumnRenderer<'a> {
    screen: ScreenSpace,
    brightness_level: usize,
    render_plan: Vec<ColumnSegment<'a>>,
    pub paintings: Vec<&'a Painting>,
}

struct ScreenSpace {
    current_pixel_index: usize,
    column_last_pixel_index: usize,
}

struct ColumnSegment<'a> {
    texture: &'a dyn TexelProvider,
    screen_space_end_y: usize,
    texture_space_x: f64,
    texture_space_start_y: f64,
    texture_space_y_increment: f64,
    should_highlight: bool,
    painting_id: String,
}

impl<'a> ColumnRenderer<'a> {
    pub fn init(
        screen_x: usize,
        screen_height: isize,
        nearest_wall_intersection: &WallCollision<'a>,
        screen_buffer: &ScreenBuffer,
        selected_painting_ids: &Vec<String>,
        camera: &Camera,
    ) -> Self {
        // Get the horizontal position on the wall that the ray hit
        let wall_x_pos = nearest_wall_intersection
            .wall
            .get_wall_space_x_position(&nearest_wall_intersection.intersection);

        // Grab the list of paintings at that position
        let paintings = nearest_wall_intersection
            .wall
            .get_paintings_in_column(wall_x_pos);

        let wall_height = nearest_wall_intersection.wall.height_metres;

        // Calculate the position of the top and bottom of the wall in screen space, AND the first position on the wall that we will be rendering
        let rasterised_wall =
            RasterisedWallColumn::new(screen_height, nearest_wall_intersection, camera);

        // Now we create a lambda we can use to add a "wall" segment to the render plan
        let wall_texture = nearest_wall_intersection.wall.texture.as_ref();
        let wall_texture_space_x = wall_x_pos * wall_texture.width_f64() / wall_height;
        let wall_texture_space_y_increment =
            (rasterised_wall.pixel_height_m * wall_texture.height_f64()) / wall_height;

        let create_wall_segment = |screen_space_start, screen_space_end_y| ColumnSegment {
            texture: wall_texture.as_ref(),
            screen_space_end_y: screen_space_end_y as usize,
            texture_space_x: wall_texture_space_x,
            texture_space_start_y: rasterised_wall.screen_y_to_wall_y(screen_space_start)
                * wall_texture.height_f64()
                / wall_height,
            texture_space_y_increment: wall_texture_space_y_increment,
            should_highlight: false,
            painting_id: String::from(""),
        };

        // Now we create the render plan for this column, by looping through each painting on the wall and adding wall/painting segments to the plan as appropriate
        let mut segment_start_y: isize = 0;
        let mut render_plan = vec![];
        for painting in &paintings {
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
                render_plan.push(create_wall_segment(
                    segment_start_y.clone(),
                    painting_top_screen_space,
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
                let texture_space_x = (wall_x_pos - painting.top_left_corner.x)
                    * painting.texture.width_f64()
                    / painting.width;

                render_plan.push(ColumnSegment {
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
            render_plan.push(create_wall_segment(
                segment_start_y,
                rasterised_wall.bottom_pixel,
            ));
        }

        // Finally we return an object containing:
        // - The render plan
        // - The paintings present in this column
        // - The pixels on the screen where this render plan should start/stop
        // - The brightness level to apply to wall
        ColumnRenderer {
            screen: ScreenSpace {
                current_pixel_index: screen_buffer
                    .coord_to_pixel_index(&screen_x, &(rasterised_wall.top_pixel as usize)),
                column_last_pixel_index: screen_buffer
                    .coord_to_pixel_index(&screen_x, &(rasterised_wall.bottom_pixel as usize)),
            },
            brightness_level: distance_to_brightness_level(nearest_wall_intersection.dist),
            render_plan,
            paintings,
        }
    }

    pub fn render_column(
        &self,
        screen_buffer: &mut ScreenBuffer,
        border_paintings: &Vec<&Painting>,
        config: &Config,
    ) {
        let mut current_pixel_index = self.screen.current_pixel_index;
        let mut screen_space_y = 0;
        for segment in &self.render_plan {
            let mut screen_pixels_processed = 0;
            let mut screen_pixels_left_to_process = segment.screen_space_end_y - screen_space_y;

            let mut tex_space_y = segment.texture_space_start_y;
            let mut highlight = segment.should_highlight;
            let highlight_entire_column = highlight
                && !border_paintings
                    .iter()
                    .any(|painting| painting.id == segment.painting_id);
            while screen_space_y < segment.screen_space_end_y
                && current_pixel_index < self.screen.column_last_pixel_index
            {
                let colour = if highlight_entire_column || highlight {
                    &config.highlight_colour
                } else {
                    segment
                        .texture
                        .get_texel(segment.texture_space_x as isize, tex_space_y as isize)
                        .at_brightness_as_rgb(self.brightness_level)
                };

                screen_buffer.render_pixel(current_pixel_index, colour);
                screen_buffer.mark_pixel_as_rendered(current_pixel_index);

                current_pixel_index += screen_buffer.column_pixel_index_increment();
                tex_space_y += segment.texture_space_y_increment;
                screen_space_y += 1;

                screen_pixels_processed += 1;
                screen_pixels_left_to_process -= 1;

                if segment.should_highlight {
                    highlight = screen_pixels_processed < config.highlight_width
                        || screen_pixels_left_to_process <= config.highlight_width;
                }
            }
        }
    }
}
