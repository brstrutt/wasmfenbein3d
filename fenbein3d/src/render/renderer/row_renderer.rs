use crate::{
    render::{screen_buffer::ScreenBuffer, texel_provider::TexelProvider},
    state::camera::Camera,
};

pub fn render_row(
    y: &usize,
    camera: &Camera,
    dist_to_plane: f64,
    texture: &dyn TexelProvider,
    brightness: usize,
    screen_buffer: &mut ScreenBuffer,
) {
    let mut x = 0;
    let mut pixel_index = screen_buffer.coord_to_pixel_index(&x, &y);
    let end_point = screen_buffer.coord_to_pixel_index(&screen_buffer.width(), &y);
    while pixel_index < end_point {
        if !screen_buffer.pixel_drawn(pixel_index) {
            let ray = camera.ray_for_column(x);
            let position = ray.origin + (ray.direction * dist_to_plane);
            let colour = texture
                .get_texel(
                    (position.x * texture.width_f64()) as isize,
                    (position.y * texture.height_f64()) as isize,
                )
                .at_brightness_as_rgb(brightness);

            screen_buffer.render_pixel(pixel_index, colour);
        }

        x += 1;
        pixel_index += screen_buffer.row_pixel_index_increment();
    }
}
