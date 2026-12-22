use crate::{
    render::{
        colour::distance_to_brightness_level::distance_to_brightness_level,
        screen_buffer::ScreenBuffer,
    },
    state::{
        camera::Camera,
        config::Config,
        world::{painting::Painting, walls::WallCollision},
    },
};

mod column_segment;
pub mod get_wall_collisions;
mod rasterised_wall_column;
use rasterised_wall_column::RasterisedWallColumn;
mod render_plan;
use render_plan::RenderPlan;

pub struct ColumnRenderer<'a> {
    screen: ScreenSpace,
    brightness_level: usize,
    pub render_plan: RenderPlan<'a>,
    pub paintings: Vec<&'a Painting>,
}

struct ScreenSpace {
    current_pixel_index: usize,
    column_last_pixel_index: usize,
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
        // Pre-calculate useful information like the top/bottom pixel coords the wall should render to, the distance we should travel down the wall every time we move down one pixel, etc
        let rasterised_wall =
            RasterisedWallColumn::new(screen_height, nearest_wall_intersection, camera);

        // Grab the list of paintings we need to render in this column
        let paintings = nearest_wall_intersection
            .wall
            .get_paintings_in_column(rasterised_wall.wall_x_pos);

        // Create the render plan for this column, by looping through each painting on the wall and adding wall/painting segments to the plan as appropriate
        let render_plan = RenderPlan::create(
            nearest_wall_intersection,
            &rasterised_wall,
            &paintings,
            selected_painting_ids,
        );

        ColumnRenderer {
            render_plan,
            screen: ScreenSpace {
                current_pixel_index: screen_buffer
                    .coord_to_pixel_index(&screen_x, &(rasterised_wall.top_pixel as usize)),
                column_last_pixel_index: screen_buffer
                    .coord_to_pixel_index(&screen_x, &(rasterised_wall.bottom_pixel as usize)),
            },
            brightness_level: distance_to_brightness_level(nearest_wall_intersection.dist),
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
        for segment in &self.render_plan.segments {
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
