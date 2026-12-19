use super::{
    column_data::ColumnData, distance_to_brightness_level::distance_to_brightness_level,
    screen_buffer::ScreenBuffer, texel_provider::TexelProvider,
};
use crate::state::{config::Config, world::painting::Painting};

pub struct ColumnRenderer<'a> {
    screen: ScreenSpace,
    brightness_level: usize,
    render_plan: Vec<ColumnSegment<'a>>,
    pub column_data: ColumnData<'a>,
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
        screen_height: &'a f64,
        column: ColumnData<'a>,
        screen_buffer: &ScreenBuffer,
        selected_painting_ids: &Vec<String>,
        camera_height: &f64,
    ) -> Self {
        let wall_height = column.nearest_wall_intersection.wall.height_metres;
        let wall_space_pixel_height = wall_height / column.height_pixels;
        let mut wall_space_pixel_increment = wall_space_pixel_height;
        let mut screen_space_wall_increment = column.height_pixels / wall_height;

        let mut wall_start_y = 0.0;

        let mut screen_start_y: isize = 0;
        let mut screen_end_y: isize = *screen_height as isize;

        let camera_height_in_wall_space = camera_height / wall_height;

        if column.height_pixels > *screen_height {
            let offscreen_pixel_count = column.height_pixels - screen_height;
            let pixels_above_top_of_screen =
                offscreen_pixel_count * (1.0 - camera_height_in_wall_space);
            let wallspace_adjustment = pixels_above_top_of_screen * wall_space_pixel_height;
            wall_start_y += wallspace_adjustment;
        } else {
            // Ceil() the result to make the resulting wall height smaller. This avoids an issue where the wall is one pixel too tall and triggers index out of bounds errors when accessing the texture array
            screen_start_y += ((screen_height - column.height_pixels)
                * (1.0 - camera_height_in_wall_space))
                .ceil() as isize;
            screen_end_y -= ((screen_height - column.height_pixels) * camera_height_in_wall_space)
                .ceil() as isize;

            //Update wall_space_pixel_increment as the start/end positions may not be exactly column_height distance apart
            wall_space_pixel_increment = wall_height / (screen_end_y - screen_start_y) as f64;
            screen_space_wall_increment = (screen_end_y - screen_start_y) as f64 / wall_height;
        }

        let wall_texture = column.nearest_wall_intersection.wall.texture.as_ref();
        let wall_texture_space_x = column.wall_x_pos * wall_texture.width_f64() / wall_height;
        let wall_texture_space_y_increment =
            (wall_space_pixel_increment * wall_texture.height_f64()) / wall_height;

        let mut segment_start_y: isize = 0;
        let wall_space_y_to_screen_space_y = |wall_space_y: f64| {
            ((wall_space_y - wall_start_y) * screen_space_wall_increment).round() as isize
        };
        let screen_space_y_to_wall_space_y = |screen_space_y: isize| {
            (screen_space_y as f64 / screen_space_wall_increment) + wall_start_y
        };

        let create_wall_segment = |screen_space_start, screen_space_end_y| ColumnSegment {
            texture: wall_texture.as_ref(),
            screen_space_end_y: screen_space_end_y as usize,
            texture_space_x: wall_texture_space_x,
            texture_space_start_y: screen_space_y_to_wall_space_y(screen_space_start)
                * wall_texture.height_f64()
                / wall_height,
            texture_space_y_increment: wall_texture_space_y_increment,
            should_highlight: false,
            painting_id: String::from(""),
        };

        let mut render_plan = vec![];
        for painting in &column.paintings {
            let painting_top_screen_space =
                wall_space_y_to_screen_space_y(painting.top_left_corner.y);
            let painting_bottom_screen_space =
                wall_space_y_to_screen_space_y(painting.bottom_right_corner.y);

            let texture_space_y_increment = painting.texture.height_f64()
                / (painting_bottom_screen_space - painting_top_screen_space) as f64;

            let texture_space_start_y = if painting_top_screen_space > segment_start_y {
                render_plan.push(create_wall_segment(
                    segment_start_y.clone(),
                    painting_top_screen_space,
                ));
                segment_start_y = painting_top_screen_space;
                0.0
            } else {
                (segment_start_y - painting_top_screen_space) as f64 * texture_space_y_increment
            };

            if painting_bottom_screen_space > segment_start_y {
                let screen_space_end_y = painting_bottom_screen_space.min(screen_end_y as isize);
                let painting_is_selected = selected_painting_ids.contains(&painting.id);
                let texture_space_x = (column.wall_x_pos - painting.top_left_corner.x)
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

        if segment_start_y < screen_end_y {
            render_plan.push(create_wall_segment(segment_start_y, screen_end_y));
        }

        ColumnRenderer {
            screen: ScreenSpace {
                current_pixel_index: screen_buffer
                    .coord_to_pixel_index(&screen_x, &(screen_start_y as usize)),
                column_last_pixel_index: screen_buffer
                    .coord_to_pixel_index(&screen_x, &(screen_end_y as usize)),
            },
            brightness_level: distance_to_brightness_level(column.distance_from_camera),
            render_plan,
            column_data: column,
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
