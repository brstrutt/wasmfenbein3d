use crate::{
    primitives::{line2d::Line2D, point2d::Point2D, ray2d::Ray2D},
    state::{camera::Camera, world::walls::WallCollision},
};

pub struct RasterisedWallColumn {
    // Stats to help render the wall to the correct pixels on the screen
    pub top_pixel: isize,
    pub bottom_pixel: isize,
    pub pixels_per_meter: f64,

    // Stats to help us find the correct colour from the wall texture without needing to convert from screen space to texture space coords every pixel
    pub highest_visible_point_m: f64,
    pub wall_x_pos: f64,
    pub wall_texture_space_x: f64,
    pub wall_texture_space_y_increment: f64,
}

impl RasterisedWallColumn {
    pub fn new(screen_height: isize, wall: &WallCollision, camera: &Camera) -> Self {
        // Create the wall as a line in vertical camera space
        let vertical_camera_space_wall = Line2D {
            start: Point2D::new(wall.dist, wall.wall.height_metres),
            end: Point2D::new(wall.dist, 0.0),
        };

        // Create rays to the top and bottom of the wall from the camera
        let wall_top_ray = Ray2D::new(
            camera.vertical_ray.origin,
            vertical_camera_space_wall.start - camera.vertical_ray.origin,
        );
        let wall_bottom_ray = Ray2D::new(
            camera.vertical_ray.origin,
            vertical_camera_space_wall.end - camera.vertical_ray.origin,
        );

        // Determine the pixel coord of the top and bottom part of the screen
        let top_ray_collision = camera.ray_top().intersection(&vertical_camera_space_wall);
        let bottom_ray_collision = camera
            .ray_bottom()
            .intersection(&vertical_camera_space_wall);
        let (top_pixel, highest_visible_point_m) = if let Some(collision) = top_ray_collision {
            (0, wall.wall.height_metres - collision.y)
        } else {
            (
                camera
                    .row_for_ray(&wall_top_ray)
                    .unwrap_or(isize::MIN)
                    .max(0),
                0.0,
            )
        };
        let (bottom_pixel, lowest_visible_point_m) = if let Some(collision) = bottom_ray_collision {
            (screen_height - 1, wall.wall.height_metres - collision.y)
        } else {
            (
                camera
                    .row_for_ray(&wall_bottom_ray)
                    .unwrap_or(isize::MAX)
                    .min(screen_height - 1),
                wall.wall.height_metres,
            )
        };

        // Calculate the height of a pixel on this wall, and how many pixels there are per meter of the wall
        let height_pixels = bottom_pixel.saturating_sub(top_pixel) as f64;
        let displayed_wall_height = lowest_visible_point_m - highest_visible_point_m;
        let pixels_per_meter = height_pixels / displayed_wall_height;
        let pixel_height_m = displayed_wall_height / height_pixels;

        // Get the horizontal position on the wall that the ray hit
        let wall_x_pos = wall.wall.get_wall_space_x_position(&wall.intersection);

        // Calculate coordinates we will use the read colours from the wall texture
        let wall_texture = wall.wall.texture.as_ref();
        let wall_texture_space_x = wall_x_pos * wall_texture.width_f64() / wall.wall.height_metres;
        let wall_texture_space_y_increment =
            (pixel_height_m * wall_texture.height_f64()) / wall.wall.height_metres;

        Self {
            top_pixel,
            bottom_pixel,
            pixels_per_meter,
            highest_visible_point_m,
            wall_x_pos,
            wall_texture_space_x,
            wall_texture_space_y_increment,
        }
    }

    pub fn screen_y_to_wall_y(&self, y: isize) -> f64 {
        (y as f64 / self.pixels_per_meter) + self.highest_visible_point_m
    }

    pub fn wall_y_to_screen_y(&self, y: f64) -> isize {
        ((y - self.highest_visible_point_m) * self.pixels_per_meter).round() as isize
    }
}
